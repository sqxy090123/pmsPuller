use std::process::{Command, Stdio};

pub fn acquire_trusted_installer_privileges(target_exe: &str) -> bool {
    println!("使用Windows 8/8.1专用方法获取TrustedInstaller权限");
    
    // Windows 8 主要使用服务方法和文件所有权方法
    if try_service_method(target_exe) {
        return true;
    }
    
    if try_file_ownership_method(target_exe) {
        return true;
    }
    
    // 回退到基本方法
    try_basic_method(target_exe)
}

fn try_service_method(target_exe: &str) -> bool {
    let service_name = "TrustedInstallerHelper";
    
    // 创建临时服务
    let create_success = Command::new("sc")
        .args(&["create", service_name, "binpath=", target_exe, "type=", "own", "start=", "auto"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false);
    
    if create_success {
        let start_success = Command::new("sc")
            .args(&["start", service_name])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|status| status.success())
            .unwrap_or(false);
        
        // 清理服务
        let _ = Command::new("sc")
            .args(&["delete", service_name])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
            
        start_success
    } else {
        false
    }
}

fn try_file_ownership_method(target_exe: &str) -> bool {
    // 获取关键系统文件所有权
    let system_file = "C:\\Windows\\System32\\config\\system";
    
    let takeown_success = Command::new("takeown")
        .args(&["/f", system_file, "/a"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false);
        
    if takeown_success {
        let icacls_success = Command::new("icacls")
            .args(&[system_file, "/grant", "administrators:F"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|status| status.success())
            .unwrap_or(false);
            
        if icacls_success {
            // 运行目标程序
            return Command::new(target_exe)
                .spawn()
                .is_ok();
        }
    }
    
    false
}

fn try_basic_method(target_exe: &str) -> bool {
    // 基本方法：尝试以最高可用权限运行
    Command::new("runas")
        .args(&["/user:Administrator", target_exe])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}