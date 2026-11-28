//! Puts xOS on a USB drive, so that a real computer can be started from it.
//!
//! The Workshop lays a USB drive out in one way: its list of partitions in
//! the form called GPT, which is the form UEFI itself lays down, and on it
//! a partition in the format called FAT32, which is the format UEFI reads.
//! UEFI allows an older form of list as well; the Workshop does not use it.
//! This finds the USB drive that is plugged in, erases it and lays it out
//! that way when it is laid out any other way, and copies xOS onto it.
//!
//! The Workshop runs inside WSL, which cannot reach a USB drive, so all of
//! this is done by Windows. The Workshop sends Windows its instructions as
//! PowerShell, the language Windows is scripted in. That makes this the one
//! part of the Workshop that works only on Windows with WSL.
//!
//! Nothing is erased unless exactly one USB drive is plugged in, it is no
//! larger than a USB stick would be, Windows does not start from it, and
//! the person has typed a word to confirm.

use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};
use std::process::Command;

/// The word the person types to allow the drive to be erased.
const CONFIRMATION: &str = "erase";

/// Where the answer comes back from the part that Windows runs with an
/// administrator's power. It is a file in Windows' folder for temporary
/// files, because that part cannot write to the Workshop directly.
const ANSWER_FILE: &str = "xOS Prepare USB.txt";

/// Looks at the USB drive, and erases it when `$Erase` is set.
///
/// It is run twice. The first time it only looks, and what it reports is
/// shown to the person. The second time Windows runs it with an
/// administrator's power, and it makes every check again before erasing,
/// including that the drive is still the one the person was shown.
///
/// It reports as lines of `name=value`.
const LOOK_AND_ERASE: &str = r#"
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$report = New-Object System.Collections.Generic.List[string]
function Say($name, $value) { $report.Add("$name=$value") }

function Main {
    Say 'temporary' ([IO.Path]::GetTempPath())

    # Windows counts an external hard drive as a USB drive too, so there has
    # to be exactly one, and no larger than a USB stick would be.
    $drives = @(Get-Disk | Where-Object { $_.BusType -eq 'USB' })
    Say 'count' $drives.Count
    if ($drives.Count -ne 1) { return }
    $drive = $drives[0]

    $volumes = @(Get-Partition -DiskNumber $drive.Number -ErrorAction SilentlyContinue |
        Where-Object { $_.DriveLetter } | ForEach-Object { Get-Volume -Partition $_ })
    $used = 0
    foreach ($volume in $volumes) { $used += $volume.Size - $volume.SizeRemaining }
    Say 'name' $drive.FriendlyName
    Say 'serial' $drive.SerialNumber
    Say 'size' $drive.Size
    Say 'letters' (($volumes | ForEach-Object { $_.DriveLetter }) -join ',')
    Say 'formats' (($volumes | ForEach-Object { $_.FileSystem }) -join ',')
    Say 'used' $used
    Say 'style' $drive.PartitionStyle
    $ready = $null
    if ($drive.PartitionStyle -eq 'GPT') {
        $ready = $volumes | Where-Object { $_.FileSystem -eq 'FAT32' } | Select-Object -First 1
    }
    if ($ready) { Say 'ready' $ready.DriveLetter }

    if ($drive.IsBoot -or $drive.IsSystem) { Say 'refused' 'windows'; return }
    if ($drive.Size -gt $Largest) { Say 'refused' 'large'; return }
    if ($drive.IsReadOnly -or $drive.OperationalStatus -ne 'Online') { Say 'refused' 'locked'; return }

    if (-not $Erase) { return }

    # From here on the drive is erased, so it has to be the very drive the
    # person was shown, and one that is not already as it should be.
    if ($drive.SerialNumber -ne $Serial -or $drive.Size -ne $Size) { Say 'refused' 'changed'; return }
    if ($ready) { Say 'refused' 'ready'; return }

    # Windows offers to format a drive the moment it sees an empty one. The
    # service that does the offering is paused while the drive is empty.
    $offering = Get-Service -Name ShellHWDetection -ErrorAction SilentlyContinue
    $paused = $false
    if ($offering -and $offering.Status -eq 'Running') {
        Stop-Service -Name ShellHWDetection -Force
        $paused = $true
    }
    try {
        $number = $drive.Number
        if ($drive.PartitionStyle -ne 'RAW') {
            Clear-Disk -Number $number -RemoveData -RemoveOEM -Confirm:$false
        }
        $style = (Get-Disk -Number $number).PartitionStyle
        if ($style -eq 'RAW') { Initialize-Disk -Number $number -PartitionStyle GPT }
        elseif ($style -ne 'GPT') { Set-Disk -Number $number -PartitionStyle GPT }

        # An ordinary partition for files, which Windows shows as a drive.
        $ordinary = '{ebd0a0a2-b9e5-4433-87c0-68b6b72699c7}'
        # Windows makes FAT32 drives of 32 GB at most.
        if ($drive.Size -gt 32GB) {
            $partition = New-Partition -DiskNumber $number -Size 31GB -GptType $ordinary -AssignDriveLetter
        } else {
            $partition = New-Partition -DiskNumber $number -UseMaximumSize -GptType $ordinary -AssignDriveLetter
        }
        Format-Volume -Partition $partition -FileSystem FAT32 -NewFileSystemLabel 'XOS' -Confirm:$false | Out-Null

        $letter = (Get-Partition -DiskNumber $number -PartitionNumber $partition.PartitionNumber).DriveLetter
        if (-not $letter) { throw 'Windows gave the new drive no letter.' }
        Say 'erased' $letter
    } finally {
        if ($paused) { Start-Service -Name ShellHWDetection }
    }
}

try { Main } catch { Say 'failed' ($_.Exception.Message -replace '\s+', ' ') }
if ($Answer) { Set-Content -LiteralPath $Answer -Value $report -Encoding UTF8 } else { $report }
"#;

/// Copies xOS's files onto the drive, then reads each one back from the
/// drive and compares it with what was sent. Files of xOS's that are not
/// wanted this time are taken off the drive.
const COPY: &str = r#"
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
try {
    foreach ($file in $NotWanted) {
        $place = Join-Path $To $file
        if (Test-Path -LiteralPath $place) { Remove-Item -LiteralPath $place -Force }
    }
    foreach ($file in $Files) {
        $source = Join-Path $From $file
        $place = Join-Path $To $file
        New-Item -ItemType Directory -Force -Path (Split-Path -Parent $place) | Out-Null
        Copy-Item -LiteralPath $source -Destination $place -Force
        if ((Get-FileHash -LiteralPath $source).Hash -ne (Get-FileHash -LiteralPath $place).Hash) {
            throw "$file did not arrive on the USB drive as it was sent."
        }
    }
    'copied=yes'
} catch { 'failed=' + ($_.Exception.Message -replace '\s+', ' ') }
"#;

/// No USB drive larger than this is ever erased, in PowerShell's way of
/// writing a size.
const LARGEST: &str = "256GB";

/// Puts the files in `folder`, each named by its place inside the folder,
/// on the USB drive that is plugged in, and takes the files that are not
/// wanted off it.
pub fn prepare(folder: &str, files: &[&str], not_wanted: &[&str]) -> Result<(), String> {
    let found = powershell(&format!("$Largest = {LARGEST}; $Erase = $false; $Answer = $null\n{LOOK_AND_ERASE}"))?;

    match found.get("count").map(String::as_str) {
        Some("1") => {}
        Some("0") => return Err("No USB drive is plugged in.".to_string()),
        Some(_) => {
            return Err("More than one USB drive is plugged in. Unplug all but the one for xOS, \
                        so that there can be no mistake about which one is meant."
                .to_string());
        }
        None => return Err(failure(&found)),
    }

    let size: u64 = number(&found, "size")?;
    let used: u64 = number(&found, "used")?;
    let letters = value(&found, "letters");
    println!("\nThe USB drive that is plugged in:\n");
    println!(
        "    {}, {}, {}, with {} on it\n",
        value(&found, "name").trim(),
        gigabytes(size),
        if letters.is_empty() {
            "not shown in Windows as a drive".to_string()
        } else {
            format!("drive {}: ({})", letters.replace(',', ": and "), value(&found, "formats").replace(',', " and "))
        },
        gigabytes(used),
    );

    match found.get("refused").map(String::as_str) {
        None => {}
        Some("windows") => return Err("Windows starts from this drive, so it is left alone.".to_string()),
        Some("large") => {
            return Err(format!(
                "It is larger than {}, which makes it more likely a hard drive than a USB stick, \
                 so it is left alone.",
                LARGEST.replace("GB", " GB")
            ));
        }
        Some(_) => return Err("Windows cannot write to this drive.".to_string()),
    }

    let letter = match found.get("ready") {
        Some(letter) => {
            println!("It is already laid out as a USB drive for xOS, so nothing is erased.");
            letter.clone()
        }
        None => erase(&found, size)?,
    };

    let from = windows_path(folder)?;
    let list = |files: &[&str]| -> String {
        let files: Vec<String> = files.iter().map(|file| quoted(&file.replace('/', "\\"))).collect();
        files.join(", ")
    };
    let copied = powershell(&format!(
        "$From = {}; $To = {}; $Files = @({}); $NotWanted = @({})\n{COPY}",
        quoted(&from),
        quoted(&format!("{letter}:\\")),
        list(files),
        list(not_wanted),
    ))?;
    if copied.get("copied").is_none() {
        return Err(failure(&copied));
    }

    println!(
        "\nxOS is on the USB drive, which is drive {letter}: in Windows. \
         Eject it in Windows before unplugging it."
    );
    Ok(())
}

/// Erases the drive and makes it FAT32, once the person has agreed, and
/// says which letter Windows gave it.
fn erase(found: &HashMap<String, String>, size: u64) -> Result<String, String> {
    println!("A USB drive for xOS is laid out in one particular way, and this one is laid out another way. To put xOS on it, the whole drive has to be erased.");
    if size > 32 << 30 {
        println!("Windows makes FAT32 drives of 32 GB at most, so afterwards it will show as a 31 GB drive.");
    }
    print!("\nEverything on it will be lost. Type {CONFIRMATION} and press Enter to go ahead, or just press Enter to leave it alone: ");
    let _ = io::stdout().flush();
    let mut typed = String::new();
    let _ = io::stdin().read_line(&mut typed);
    if typed.trim() != CONFIRMATION {
        return Err("\nThe USB drive was left alone.".to_string());
    }

    let answer_in_windows = format!("{}{ANSWER_FILE}", value(found, "temporary"));
    let answer = linux_path(&answer_in_windows)?;
    let _ = fs::remove_file(&answer);

    println!("\nWindows will now ask for permission, because erasing a drive needs an administrator.");
    let erasing = format!(
        "$Largest = {LARGEST}; $Erase = $true; $Serial = {}; $Size = [UInt64]{size}; $Answer = {}\n{LOOK_AND_ERASE}",
        quoted(value(found, "serial")),
        quoted(&answer_in_windows),
    );
    // Windows runs a program with an administrator's power only after asking
    // the person, in a window of its own.
    let ask_windows = format!(
        "Start-Process -FilePath powershell.exe -Verb RunAs -Wait -WindowStyle Hidden \
         -ArgumentList '-NoProfile','-NonInteractive','-EncodedCommand','{}'",
        for_powershell(&erasing),
    );
    let _ = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", &ask_windows])
        .output();

    let Ok(written) = fs::read_to_string(&answer) else {
        return Err("Windows was not given permission, so the USB drive was left alone.".to_string());
    };
    let _ = fs::remove_file(&answer);
    let done = report(&written);
    match done.get("erased") {
        Some(letter) => {
            println!("The drive has been erased and laid out afresh.");
            Ok(letter.clone())
        }
        None if done.get("refused").is_some_and(|why| why == "changed") => {
            Err("The USB drive is not the one that was shown a moment ago, so it was left alone.".to_string())
        }
        None => Err(failure(&done)),
    }
}

/// Runs PowerShell and gives back what it reported.
fn powershell(script: &str) -> Result<HashMap<String, String>, String> {
    let output = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-EncodedCommand", &for_powershell(script)])
        .output()
        .map_err(|_| {
            "Preparing a USB drive is done by Windows, and Windows could not be reached. \
             This command works only where the Workshop runs inside WSL on Windows."
                .to_string()
        })?;
    Ok(report(&String::from_utf8_lossy(&output.stdout)))
}

/// Reads lines of `name=value`.
fn report(text: &str) -> HashMap<String, String> {
    text.trim_start_matches('\u{FEFF}')
        .lines()
        .filter_map(|line| line.trim_end_matches('\r').split_once('='))
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect()
}

fn value<'a>(report: &'a HashMap<String, String>, name: &str) -> &'a str {
    report.get(name).map_or("", String::as_str)
}

fn number(report: &HashMap<String, String>, name: &str) -> Result<u64, String> {
    value(report, name).parse().map_err(|_| failure(report))
}

/// What to say when Windows did not do what was asked.
fn failure(report: &HashMap<String, String>) -> String {
    match report.get("failed") {
        Some(why) => format!("Windows could not do it. It said: {why}"),
        None => "Windows did not answer in the way expected, so nothing more was done.".to_string(),
    }
}

fn gigabytes(bytes: u64) -> String {
    format!("{:.1} GB", bytes as f64 / (1u64 << 30) as f64)
}

/// The path Windows knows a folder of the Workshop's by.
fn windows_path(path: &str) -> Result<String, String> {
    converted_path(&["-a", "-w", path])
}

/// The path the Workshop knows a file of Windows' by.
fn linux_path(path: &str) -> Result<String, String> {
    converted_path(&["-u", path])
}

fn converted_path(arguments: &[&str]) -> Result<String, String> {
    let output = Command::new("wslpath")
        .args(arguments)
        .output()
        .map_err(|error| format!("wslpath could not be run: {error}"))?;
    let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if !output.status.success() || path.is_empty() {
        return Err(format!("wslpath could not convert {}.", arguments[arguments.len() - 1]));
    }
    Ok(path)
}

/// Text as PowerShell takes it inside single quotes, where a single quote
/// that belongs to the text is written twice.
fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', "''"))
}

/// A whole script in the form PowerShell takes on its command line, where
/// quotes and new lines would otherwise be mangled on the way: sixteen bits
/// to a character, then written out in base64, which spells any bytes with
/// sixty-four plain characters.
fn for_powershell(script: &str) -> String {
    const CHARACTERS: &[u8; 64] =
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

    let bytes: Vec<u8> = script.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let mut text = String::new();
    for three in bytes.chunks(3) {
        let bits = (three[0] as u32) << 16
            | (*three.get(1).unwrap_or(&0) as u32) << 8
            | *three.get(2).unwrap_or(&0) as u32;
        for place in 0..4 {
            if place <= three.len() {
                text.push(CHARACTERS[(bits >> (18 - 6 * place) & 63) as usize] as char);
            } else {
                text.push('=');
            }
        }
    }
    text
}
