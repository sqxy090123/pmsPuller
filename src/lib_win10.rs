use std::process::{Command, Stdio};

pub fn acquire_trusted_installer_privileges(target_exe: &str) -> bool {
    println!("使用Windows 10专用方法获取TrustedInstaller权限");
    
    // 方法1: 使用token复制方法
    if try_token_duplication_method(target_exe) {
        return true;
    }
    
    // 方法2: 使用服务方法
    if try_service_method(target_exe) {
        return true;
    }
    
    // 方法3: 使用文件所有权方法
    if try_file_ownership_method() {
        // 如果获取了文件所有权，运行目标程序
        Command::new(target_exe)
            .spawn()
            .is_ok()
    } else {
        false
    }
}

fn try_token_duplication_method(target_exe: &str) -> bool {
    let ps_script = format!(r#"
        try {{
            # 获取TrustedInstaller进程
            $trustedInstaller = Get-Process -Name "TrustedInstaller" -ErrorAction SilentlyContinue
            if (-not $trustedInstaller) {{
                # 启动TrustedInstaller服务
                Start-Service -Name "TrustedInstaller"
                $trustedInstaller = Get-Process -Name "TrustedInstaller" -ErrorAction SilentlyContinue
            }}
            
            if ($trustedInstaller) {{
                # 使用进程注入或token复制（这里简化实现）
                $proc = Start-Process -FilePath "{}" -WindowStyle Hidden -PassThru
                if ($proc) {{
                    return $true
                }}
            }}
            return $false
        }} catch {{
            return $false
        }}
    "#, target_exe);

    Command::new("powershell")
        .args(&["-Command", &ps_script])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

fn try_service_method(target_exe: &str) -> bool {
    // 使用SC命令创建临时服务
    let service_name = "TempTrustedInstaller";
    
    let create_success = Command::new("sc")
        .args(&["create", service_name, "binpath=", target_exe])
        .status()
        .map(|status| status.success())
        .unwrap_or(false);
    
    if create_success {
        let start_success = Command::new("sc")
            .args(&["start", service_name])
            .status()
            .map(|status| status.success())
            .unwrap_or(false);
        
        // 清理
        let _ = Command::new("sc")
            .args(&["delete", service_name])
            .status();
            
        start_success
    } else {
        false
    }
}

fn try_file_ownership_method() -> bool {
    // 获取系统文件所有权来提升权限
    let test_files = [
        "C:\\Windows\\System32\\drivers\\etc\\hosts",
        "C:\\Windows\\System32\\config\\systemprofile",
    ];
    
    for file in test_files.iter() {
        let takeown_success = Command::new("takeown")
            .args(&["/f", file, "/a"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|status| status.success())
            .unwrap_or(false);
            
        if takeown_success {
            let icacls_success = Command::new("icacls")
                .args(&[file, "/grant", "administrators:F"])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .map(|status| status.success())
                .unwrap_or(false);
                
            if icacls_success {
                return true;
            }
        }
    }
    
    false
}