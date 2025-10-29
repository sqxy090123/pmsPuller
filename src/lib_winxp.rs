use std::process::{Command, Stdio};

pub fn acquire_trusted_installer_privileges(target_exe: &str) -> bool {
    println!("使用Windows 7专用方法获取TrustedInstaller权限");
    
    // Windows 7 主要依赖服务方法和runas命令
    if try_service_method(target_exe) {
        return true;
    }
    
    if try_runas_method(target_exe) {
        return true;
    }
    
    // 尝试文件所有权方法
    try_file_ownership_method(target_exe)
}

fn try_service_method(target_exe: &str) -> bool {
    // Windows 7 服务方法
    let service_name = "Win7TrustedHelper";
    
    let create_success = Command::new("sc")
        .args(&["create", service_name, "binpath=", target_exe])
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
        
        // 删除服务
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

fn try_runas_method(target_exe: &str) -> bool {
    // 使用runas命令以管理员身份运行
    Command::new("runas")
        .args(&["/user:Administrator", target_exe])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

fn try_file_ownership_method(target_exe: &str) -> bool {
    // Windows 7 文件所有权方法
    let target_file = "C:\\Windows\\System32\\drivers\\etc\\hosts";
    
    let takeown_success = Command::new("takeown")
        .args(&["/f", target_file])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false);
        
    if takeown_success {
        let icacls_success = Command::new("icacls")
            .args(&[target_file, "/grant", "%username%:F"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|status| status.success())
            .unwrap_or(false);
            
        if icacls_success {
            return Command::new(target_exe)
                .spawn()
                .is_ok();
        }
    }
    
    false
}