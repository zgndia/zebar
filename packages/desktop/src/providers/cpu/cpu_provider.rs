use serde::{Deserialize, Serialize};

use crate::{
  common::SyncInterval,
  providers::{
    CommonProviderState, Provider, ProviderInputMsg, RuntimeType,
  },
};

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CpuProviderConfig {
  pub refresh_interval: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CpuOutput {
  pub frequency: u64,
  pub usage: f32,
  pub gpu_usage: Option<f32>,
  pub logical_core_count: usize,
  pub physical_core_count: usize,
  pub vendor: String,
}

#[cfg(any(target_os = "windows", test))]
fn calc_cpu_usage(
  prev: (u64, u64, u64),
  curr: (u64, u64, u64),
) -> Option<f32> {
  let d_idle = curr.0.saturating_sub(prev.0);
  let d_kern = curr.1.saturating_sub(prev.1);
  let d_user = curr.2.saturating_sub(prev.2);
  let d_total = d_kern.saturating_add(d_user);

  if d_total == 0 {
    return Some(0.0);
  }

  let pct = (1.0 - (d_idle as f64 / d_total as f64)) * 100.0;
  Some(pct.clamp(0.0, 100.0) as f32)
}

#[cfg(target_os = "windows")]
mod windows_sysmon {
  use std::{
    ffi::c_void, io::ErrorKind, os::windows::process::CommandExt,
    process::Command,
  };

  use windows::{
    core::{s, w},
    Win32::{
      Foundation::{FreeLibrary, FILETIME, HMODULE},
      System::{
        LibraryLoader::{GetProcAddress, LoadLibraryW},
        Threading::GetSystemTimes,
      },
    },
  };

  use super::calc_cpu_usage;

  const CREATE_NO_WINDOW: u32 = 0x0800_0000;

  #[repr(C)]
  struct NvmlUtilization {
    gpu: u32,
    memory: u32,
  }

  type NvmlInitV2Fn = unsafe extern "C" fn() -> i32;
  type NvmlShutdownFn = unsafe extern "C" fn() -> i32;
  type NvmlDeviceGetHandleByIndexV2Fn =
    unsafe extern "C" fn(u32, *mut *mut c_void) -> i32;
  type NvmlDeviceGetUtilizationRatesFn =
    unsafe extern "C" fn(*mut c_void, *mut NvmlUtilization) -> i32;

  struct NvmlHandle {
    module: HMODULE,
    device: *mut c_void,
    get_utilization: NvmlDeviceGetUtilizationRatesFn,
    shutdown: NvmlShutdownFn,
  }

  // SAFETY: The NVML module handle and device pointer are only accessed
  // through `&mut self` on the single `CpuProvider` sync worker thread.
  unsafe impl Send for NvmlHandle {}

  impl NvmlHandle {
    fn try_init() -> Option<Self> {
      unsafe {
        let module = LoadLibraryW(w!("nvml.dll")).ok()?;

        let init_proc = GetProcAddress(module, s!("nvmlInit_v2"));
        let get_handle_proc =
          GetProcAddress(module, s!("nvmlDeviceGetHandleByIndex_v2"));
        let get_util_proc =
          GetProcAddress(module, s!("nvmlDeviceGetUtilizationRates"));
        let shutdown_proc = GetProcAddress(module, s!("nvmlShutdown"));

        let (
          Some(init_fn),
          Some(get_handle_fn),
          Some(get_util_fn),
          Some(shutdown_fn),
        ) = (init_proc, get_handle_proc, get_util_proc, shutdown_proc)
        else {
          let _ = FreeLibrary(module);
          return None;
        };

        let init: NvmlInitV2Fn = std::mem::transmute(init_fn);
        let get_handle: NvmlDeviceGetHandleByIndexV2Fn =
          std::mem::transmute(get_handle_fn);
        let get_utilization: NvmlDeviceGetUtilizationRatesFn =
          std::mem::transmute(get_util_fn);
        let shutdown: NvmlShutdownFn = std::mem::transmute(shutdown_fn);

        if init() != 0 {
          let _ = FreeLibrary(module);
          return None;
        }

        let mut device: *mut c_void = std::ptr::null_mut();
        if get_handle(0, &mut device) != 0 || device.is_null() {
          let _ = shutdown();
          let _ = FreeLibrary(module);
          return None;
        }

        Some(Self {
          module,
          device,
          get_utilization,
          shutdown,
        })
      }
    }

    fn read_gpu_usage(&self) -> Option<f32> {
      let mut util = NvmlUtilization { gpu: 0, memory: 0 };
      let status =
        unsafe { (self.get_utilization)(self.device, &mut util) };
      if status == 0 {
        Some(util.gpu.min(100) as f32)
      } else {
        None
      }
    }
  }

  impl Drop for NvmlHandle {
    fn drop(&mut self) {
      unsafe {
        let _ = (self.shutdown)();
        let _ = FreeLibrary(self.module);
      }
    }
  }

  fn filetime_to_u64(ft: FILETIME) -> u64 {
    (u64::from(ft.dwHighDateTime) << 32) | u64::from(ft.dwLowDateTime)
  }

  fn get_system_times() -> Option<(u64, u64, u64)> {
    let mut idle = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();

    unsafe {
      GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user))
        .ok()?;
    }

    Some((
      filetime_to_u64(idle),
      filetime_to_u64(kernel),
      filetime_to_u64(user),
    ))
  }

  pub struct WindowsSysmon {
    prev_times: Option<(u64, u64, u64)>,
    nvml: Option<NvmlHandle>,
    nvidia_smi_unavailable: bool,
  }

  impl WindowsSysmon {
    pub fn new() -> Self {
      Self {
        prev_times: get_system_times(),
        nvml: NvmlHandle::try_init(),
        nvidia_smi_unavailable: false,
      }
    }

    pub fn sample_cpu_usage(&mut self) -> Option<f32> {
      let curr = get_system_times()?;
      let prev = self.prev_times.replace(curr)?;
      calc_cpu_usage(prev, curr)
    }

    pub fn sample_gpu_usage(&mut self) -> Option<f32> {
      if let Some(nvml) = &self.nvml {
        if let Some(usage) = nvml.read_gpu_usage() {
          return Some(usage);
        }
      }

      if self.nvidia_smi_unavailable {
        return None;
      }

      match Command::new("nvidia-smi")
        .args([
          "--query-gpu=utilization.gpu",
          "--format=csv,noheader,nounits",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
      {
        Ok(output) if output.status.success() => {
          let stdout = String::from_utf8_lossy(&output.stdout);
          let first_line = stdout.lines().next()?.trim();
          let val = first_line.parse::<f32>().ok()?;
          Some(val.clamp(0.0, 100.0))
        }
        Err(err) if err.kind() == ErrorKind::NotFound => {
          self.nvidia_smi_unavailable = true;
          None
        }
        _ => None,
      }
    }
  }
}

pub struct CpuProvider {
  config: CpuProviderConfig,
  common: CommonProviderState,
  #[cfg(target_os = "windows")]
  sysmon: windows_sysmon::WindowsSysmon,
}

impl CpuProvider {
  pub fn new(
    config: CpuProviderConfig,
    common: CommonProviderState,
  ) -> CpuProvider {
    CpuProvider {
      config,
      common,
      #[cfg(target_os = "windows")]
      sysmon: windows_sysmon::WindowsSysmon::new(),
    }
  }

  fn run_interval(&mut self) -> anyhow::Result<CpuOutput> {
    let mut sysinfo = self.common.sysinfo.blocking_lock();
    sysinfo.refresh_cpu();

    #[cfg(target_os = "windows")]
    let usage = self
      .sysmon
      .sample_cpu_usage()
      .unwrap_or_else(|| sysinfo.global_cpu_info().cpu_usage());
    #[cfg(not(target_os = "windows"))]
    let usage = sysinfo.global_cpu_info().cpu_usage();

    #[cfg(target_os = "windows")]
    let gpu_usage = self.sysmon.sample_gpu_usage();
    #[cfg(not(target_os = "windows"))]
    let gpu_usage = None;

    Ok(CpuOutput {
      usage,
      gpu_usage,
      frequency: sysinfo.global_cpu_info().frequency(),
      logical_core_count: sysinfo.cpus().len(),
      physical_core_count: sysinfo
        .physical_core_count()
        .unwrap_or(sysinfo.cpus().len()),
      vendor: sysinfo.global_cpu_info().vendor_id().into(),
    })
  }
}

impl Provider for CpuProvider {
  fn runtime_type(&self) -> RuntimeType {
    RuntimeType::Sync
  }

  fn start_sync(&mut self) {
    let mut interval = SyncInterval::new(self.config.refresh_interval);

    loop {
      crossbeam::select! {
        recv(interval.tick()) -> _ => {
          let output = self.run_interval();
          self.common.emitter.emit_output(output);
        }
        recv(self.common.input.sync_rx) -> input => {
          if let Ok(ProviderInputMsg::Stop) = input {
            break;
          }
        }
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::{calc_cpu_usage, CpuOutput};

  #[test]
  fn calc_cpu_usage_handles_typical_and_edge_cases() {
    assert_eq!(calc_cpu_usage((0, 0, 0), (100, 100, 0)), Some(0.0));
    assert_eq!(calc_cpu_usage((0, 0, 0), (50, 50, 50)), Some(50.0));
    assert_eq!(calc_cpu_usage((0, 0, 0), (0, 50, 50)), Some(100.0));
    assert_eq!(calc_cpu_usage((10, 20, 30), (10, 20, 30)), Some(0.0));
    // Idle delta > total delta clamps to 0.0.
    assert_eq!(calc_cpu_usage((0, 0, 0), (200, 50, 50)), Some(0.0));
  }

  #[test]
  fn cpu_output_serializes_gpu_usage_in_camel_case() {
    let output = CpuOutput {
      frequency: 3600,
      usage: 24.5,
      gpu_usage: Some(42.0),
      logical_core_count: 16,
      physical_core_count: 8,
      vendor: "GenuineIntel".into(),
    };

    let json = serde_json::to_value(output).unwrap();
    assert_eq!(json["gpuUsage"], serde_json::json!(42.0));
    assert_eq!(json["usage"], serde_json::json!(24.5));
  }
}
