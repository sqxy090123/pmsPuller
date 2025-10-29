mod lib_win11;
mod lib_win10;
mod lib_win8;
mod lib_win7;
mod lib_winxp;

use eframe::egui;
use std::env;
use std::process::Command;

fn main() -> Result<(), eframe::Error> {
    // 检查命令行参数
    let args: Vec<String> = env::args().collect();
    if args.len() > 1 {
        // 命令行模式：提权运行指定程序
        let target_exe = &args[1];
        if run_with_privileges(target_exe) {
            println!("成功以TrustedInstaller权限运行: {}", target_exe);
            let _ = Command::new(target_exe).spawn();
        } else {
            println!("无法获取TrustedInstaller权限");
        }
        return Ok(());
    }

    // GUI模式
    let options = eframe::NativeOptions {
        initial_window_size: Some(egui::vec2(400.0, 300.0)),
        ..Default::default()
    };
    
    eframe::run_native(
        "TrustedInstaller 权限工具",
        options,
        Box::new(|_cc| Box::new(TrustedInstallerApp::default())),
    )
}

struct TrustedInstallerApp {
    status: String,
    is_elevated: bool,
    os_version: String,
}

impl Default for TrustedInstallerApp {
    fn default() -> Self {
        let version = detect_windows_version();
        Self {
            status: format!("就绪 - 检测到 {}", version),
            is_elevated: false,
            os_version: version,
        }
    }
}

impl eframe::App for TrustedInstallerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("TrustedInstaller 权限获取工具");
            ui.label(format!("操作系统: {}", self.os_version));
            ui.separator();
            
            ui.label("当前状态:");
            ui.monospace(&self.status);
            
            ui.add_space(20.0);
            
            if ui.button("一键提权并打开CMD").clicked() {
                self.acquire_privileges_and_open_cmd();
            }
            
            ui.add_space(10.0);
            
            ui.label("或者将可执行文件拖拽到本程序上自动提权运行");
            
            ui.add_space(20.0);
            
            if self.is_elevated {
                ui.colored_label(egui::Color32::GREEN, "✓ 已获得TrustedInstaller权限");
            }
        });
    }
}

impl TrustedInstallerApp {
    fn acquire_privileges_and_open_cmd(&mut self) {
        self.status = "正在尝试获取TrustedInstaller权限...".to_string();
        
        if run_with_privileges("cmd.exe") {
            self.status = "成功获取TrustedInstaller权限!".to_string();
            self.is_elevated = true;
        } else {
            self.status = "无法获取TrustedInstaller权限".to_string();
        }
    }
}

fn detect_windows_version() -> String {
    unsafe {
        use winapi::um::sysinfoapi::{GetVersion, GetSystemMetrics};
        
        let version = GetVersion();
        let major = version as u32 & 0xFF;
        let minor = (version >> 8) as u32 & 0xFF;
        let build = (version >> 16) as u32 & 0xFFFF;
        
        if major == 10 && build >= 22000 {
            "Windows 11".to_string()
        } else if major == 10 {
            "Windows 10".to_string()
        } else if major == 6 {
            if minor == 3 {
                "Windows 8.1".to_string()
            } else if minor == 2 {
                "Windows 8".to_string()
            } else if minor == 1 {
                "Windows 7".to_string()
            } else if minor == 0 {
                "Windows Vista".to_string()
            } else {
                format!("Windows {}.{}", major, minor)
            }
        } else if major == 5 {
            if minor == 1 {
                "Windows XP".to_string()
            } else if minor == 0 {
                "Windows 2000".to_string()
            } else {
                format!("Windows {}.{}", major, minor)
            }
        } else {
            format!("Windows {}.{}.{}", major, minor, build)
        }
    }
}

fn run_with_privileges(target_exe: &str) -> bool {
    let version = detect_windows_version();
    
    if version.contains("Windows 11") {
        lib_win11::acquire_trusted_installer_privileges(target_exe)
    } else if version.contains("Windows 10") {
        lib_win10::acquire_trusted_installer_privileges(target_exe)
    } else if version.contains("Windows 8") {
        lib_win8::acquire_trusted_installer_privileges(target_exe)
    } else if version.contains("Windows 7") {
        lib_win7::acquire_trusted_installer_privileges(target_exe)
    } else if version.contains("Windows XP") {
        lib_winxp::acquire_trusted_installer_privileges(target_exe)
    } else {
        // 默认使用Windows 10的方法
        lib_win10::acquire_trusted_installer_privileges(target_exe)
    }
}