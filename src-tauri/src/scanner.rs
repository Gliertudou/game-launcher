use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct InstalledGame {
    pub name: String,
    pub exe_path: String,
    pub icon_path: String,
}

fn to_utf16le(s: &str) -> Vec<u8> {
    s.encode_utf16().flat_map(|c| c.to_le_bytes()).collect()
}

fn base64_encode(data: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut result = String::new();
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        result.push(ALPHABET[((triple >> 18) & 0x3F) as usize] as char);
        result.push(ALPHABET[((triple >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            result.push(ALPHABET[((triple >> 6) & 0x3F) as usize] as char);
        } else {
            result.push('=');
        }
        if chunk.len() > 2 {
            result.push(ALPHABET[(triple & 0x3F) as usize] as char);
        } else {
            result.push('=');
        }
    }
    result
}

pub fn scan_installed_games() -> Result<Vec<InstalledGame>, String> {
    let script = r#"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$paths = @(
    'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*',
    'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*',
    'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*'
)
$keywords = @('游戏','Game','Steam','Epic','Riot','Origin','Ubisoft','Blizzard','Battle.net','GOG','Launcher','Play','LoL','Valorant','Minecraft','Roblox','Fortnite','Dota','Honkai','原神','崩坏','星穹','绝区','鸣潮','幻塔','明日','王者','和平','第五','阴阳','碧蓝','少女','战双','深空','尘白','千年','无尽','命运','Fate','Genshin','Zenless','Wuthering','Arknights','Azur','Punishing','Nikke','CS2','Counter','Overwatch','Diablo','Warcraft','StarCraft','Hearthstone','CIV','Civilization','TotalWar','AgeOfEmpires','RedDead','GTA','FarCry','Assassin','Cyberpunk','Witcher','Skyrim','Fallout','EldenRing','DarkSouls','Halo','Forza','Doom','Quake','Wolfenstein','NeedForSpeed','Battlefield','CallOfDuty','Apex','RainbowSix','Destiny','Warframe','PathOfExile','Terraria','Stardew','Factorio','RimWorld','DeadCells','Hades','Celeste','HollowKnight')
$items = @()
foreach ($p in $paths) {
    if (Test-Path $p) {
        $items += Get-ItemProperty $p -ErrorAction SilentlyContinue
    }
}
$seen = @{}
$results = @()
foreach ($item in $items) {
    $name = $item.DisplayName
    if ([string]::IsNullOrWhiteSpace($name)) { continue }
    if ($seen.ContainsKey($name)) { continue }
    if ($item.SystemComponent -eq 1) { continue }
    $isGame = $false
    foreach ($kw in $keywords) {
        if ($name -like "*$kw*") { $isGame = $true; break }
    }
    $uninstallStr = $item.UninstallString
    if (-not $isGame -and -not [string]::IsNullOrWhiteSpace($uninstallStr) -and $uninstallStr -match '\.exe') {
        $isGame = $true
    }
    if (-not $isGame) { continue }
    $exePath = ''
    $installLoc = $item.InstallLocation
    if (-not [string]::IsNullOrWhiteSpace($installLoc)) {
        try {
            $exeFiles = Get-ChildItem -Path $installLoc -Filter '*.exe' -ErrorAction SilentlyContinue | Where-Object { $_.Name -notmatch 'uninstall|uninst|setup|helper|update|crash|report|redist|vc_redist|dxsetup|install' }
            if ($exeFiles) { $exePath = $exeFiles[0].FullName }
        } catch {}
    }
    if ([string]::IsNullOrWhiteSpace($exePath) -and -not [string]::IsNullOrWhiteSpace($uninstallStr)) {
        if ($uninstallStr -match '"([^"]+\.exe)"') { $exePath = $Matches[1] }
        elseif ($uninstallStr -match '(\S+\.exe)') { $exePath = $Matches[1] }
    }
    $seen[$name] = $true
    $results += @{ name = $name; exe_path = $exePath; icon_path = '' }
}
if ($results.Count -eq 0) {
    Write-Output '[]'
} else {
    $results | ConvertTo-Json -Compress
}
"#;

    let encoded = base64_encode(&to_utf16le(script));

    let output = std::process::Command::new("powershell")
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-EncodedCommand",
            &encoded,
        ])
        .output()
        .map_err(|e| format!("PowerShell 执行失败: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("PowerShell 脚本执行错误: {}", stderr));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let trimmed = stdout
        .trim()
        .strip_prefix('\u{FEFF}')
        .unwrap_or(stdout.trim());

    if trimmed.is_empty() || trimmed == "[]" {
        return Ok(Vec::new());
    }

    let games: Vec<InstalledGame> = if trimmed.starts_with('[') {
        serde_json::from_str(trimmed).map_err(|e| format!("JSON 解析失败: {}", e))?
    } else {
        let single: InstalledGame =
            serde_json::from_str(trimmed).map_err(|e| format!("JSON 解析失败: {}", e))?;
        vec![single]
    };

    Ok(games)
}
