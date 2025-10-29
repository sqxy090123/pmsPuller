use std::process::{Command, Stdio};

pub fn acquire_trusted_installer_privileges(target_exe: &str) -> bool {
    println!("使用Windows 11专用方法获取TrustedInstaller权限");
    
    // 方法1: 使用PowerShell和NtObjectManager
    if try_nt_object_method(target_exe) {
        return true;
    }
    
    // 方法2: 使用服务控制管理器
    if try_service_method(target_exe) {
        return true;
    }
    
    // 方法3: 使用PSTools方法（如果可用）
    if try_pstools_method(target_exe) {
        return true;
    }
    
    false
}

fn try_nt_object_method(target_exe: &str) -> bool {
    let ps_script = format!(r#"
        try {{
            # 尝试启动TrustedInstaller服务
            Start-Service -Name "TrustedInstaller" -ErrorAction SilentlyContinue
            # 使用NtObjectManager模块
            Import-Module NtObjectManager -ErrorAction SilentlyContinue
            if (Get-Module -Name NtObjectManager) {{
                $process = Get-NtProcess -Name "TrustedInstaller.exe" -First 1
                if ($process) {{
                    $new_process = New-Win32Process "{}" -ParentProcess $process -CreationFlags NewConsole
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
    // 创建临时服务来获取权限
    let service_name = "TempTrustedInstallerSvc";
    
    // 创建服务
    let create_success = Command::new("sc")
        .args(&["create", service_name, "binpath=", target_exe, "type=", "own", "start=", "demand"])
        .status()
        .map(|status| status.success())
        .unwrap_or(false);
    
    if create_success {
        // 启动服务
        let start_success = Command::new("sc")
            .args(&["start", service_name])
            .status()
            .map(|status| status.success())
            .unwrap_or(false);
        
        // 清理服务
        let _ = Command::new("sc")
            .args(&["delete", service_name])
            .status();
            
        start_success
    } else {
        false
    }
}

fn try_pstools_method(target_exe: &str) -> bool {
    // 尝试使用PsExec（如果系统中已安装）
    Command::new("psexec")
        .args(&["-i", "-s", target_exe])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}