use std::path::Path;

use notify_rust::Notification;

pub fn notify_saved(path: &Path) -> anyhow::Result<()> {
    let _notif = Notification::new()
        .summary("saved")
        .body(&path.to_string_lossy())
        .icon("document-save")
        // .action("open", "open")
        .timeout(3000)
        .show()?;

    // notif.wait_for_action(|action| match action {
    //     "__closed" => println!("closed"),
    //     _ => println!("timeout"),
    // });

    Ok(())
}
