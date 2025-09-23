use tray_item::{TrayItem, IconSource};
use std::process::Command;
use std::thread;
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Only show the autostart dialog if not already running in background
    if std::env::args().count() == 1 { // No arguments passed
        let enable_autostart = Command::new("osascript")
            .arg("-e")
            .arg("display dialog \"Would you like Retype to start automatically when you login?\" buttons {\"No\", \"Yes\"} default button \"Yes\"")
            .output()?;

        if String::from_utf8_lossy(&enable_autostart.stdout).contains("Yes") {
            let _ = add_to_login_items();
        }
    }

    let mut tray = TrayItem::new("Retype", IconSource::Resource(""))?;

    tray.add_menu_item("Enter text", move || {
         let script = r#"
            display dialog "Enter text to retype:" default answer "" with title "Retype App" buttons {"Cancel", "Retype in 5 seconds"} default button "Retype in 5 seconds"
            set theResult to result
            if button returned of theResult is "Retype in 5 seconds" then
                return text returned of theResult
            else
                return ""
            end if
        "#;

        let output = Command::new("osascript")
            .arg("-e")
            .arg(script)
            .output();

        println!("Output: {:?}", output); // Debug output

        let text = match output {
            Ok(output) if output.status.success() => {
                let result = String::from_utf8_lossy(&output.stdout);
                println!("Raw output: '{}'", result); // Debug output
                let text = result.trim();
                if text.is_empty() {
                    return; // User cancelled
                }
                text.to_string()
            }
            Ok(output) => {
                println!("Command failed: {:?}", output); // Debug output
                let _ = Command::new("osascript")
                    .arg("-e")
                    .arg("display dialog \"Failed to get text input (command failed)\" with title \"Error\" buttons {\"OK\"}")
                    .status();
                return;
            }
            Err(e) => {
                println!("Command error: {:?}", e); // Debug output
                let _ = Command::new("osascript")
                    .arg("-e")
                    .arg(&format!("display dialog \"Failed to execute command: {}\" with title \"Error\" buttons {{\"OK\"}}", e))
                    .status();
                return;
            }
        };

        println!("Text to type: '{}'", text); // Debug output

        // Show countdown
        let countdown_result = Command::new("osascript")
            .arg("-e")
            .arg("display dialog \"Place your cursor where you want to type!\\n\\nText will be entered in 5 seconds...\" with title \"Get Ready\" buttons {\"OK\"} giving up after 5")
            .status();
            
        println!("Countdown result: {:?}", countdown_result); // Debug output

        thread::sleep(Duration::from_secs(5));

        // Type the text - using a different approach that's more reliable
        let apple_script = format!(
            r#"
            tell application "System Events"
                keystroke "{}"
            end tell
            "#,
            text.replace("\"", "\\\"")
        );

        println!("AppleScript: {}", apple_script); // Debug output

        let type_result = Command::new("osascript")
            .arg("-e")
            .arg(&apple_script)
            .status();
            
        println!("Type result: {:?}", type_result); // Debug output

        match type_result {
            Ok(_) => {
                // let _ = Command::new("osascript")
                //     .arg("-e")
                //     .arg("display dialog \"Text typed successfully!\" with title \"Done\" buttons {\"OK\"}")
                //     .status();
            }
            Err(e) => {
                let _ = Command::new("osascript")
                    .arg("-e")
                    .arg(&format!("display dialog \"Error typing text:\\n{}\\n\\nMake sure Accessibility permissions are granted in System Preferences > Security & Privacy > Privacy > Accessibility.\" with title \"Error\" buttons {{\"OK\"}}", e))
                    .status();
            }
        }
    })?;

    let inner = tray.inner_mut();
    inner.add_quit_item("Quit");
    inner.display();

    return Ok(());
}

fn add_to_login_items() -> Result<(), Box<dyn std::error::Error>> {
    let app_path = std::env::current_exe()?;
    let home_dir = std::env::var("HOME")?;
    let launch_agents_dir = format!("{}/Library/LaunchAgents", home_dir);
    let plist_path = format!("{}/com.nt202.retype.plist", launch_agents_dir);
    
    let plist_content = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>com.nt202.retype</string>
    <key>ProgramArguments</key>
    <array>
        <string>{}</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <false/>
</dict>
</plist>"#,
        app_path.display()
    );
    
    std::fs::create_dir_all(&launch_agents_dir)?;
    std::fs::write(&plist_path, plist_content)?;
    
    // Load the launch agent
    Command::new("launchctl")
        .arg("load")
        .arg(&plist_path)
        .status()?;
    
    Ok(())
}
