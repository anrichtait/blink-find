use std::process::{Command, Stdio};
use std::path::{Path, PathBuf};
use std::env;
use crate::config::Config;

/// Project Find - Find files within the current project scope
/// Determines project root by walking up directories to find project markers
pub fn run(config: &Config) -> Result<(), Box<dyn std::error::Error>> {
    // Find the project root directory
    let project_root = find_project_root(config)?;

    println!("Searching in project: {}", project_root.display());

    let mut fd_args = vec!["--hidden", "--follow", "--type", "f"];

    // Add exclusion patterns
    for exclude in &config.exclude {
        fd_args.push("--exclude");
        fd_args.push(exclude);
    }

    // Set max depth if configured
    let depth_str;
    if let Some(depth) = config.max_depth {
        fd_args.push("--max-depth");
        depth_str = depth.to_string();
        fd_args.push(&depth_str);
    }

    // Search pattern (all files)
    fd_args.push(".");

    // Search only in the project root
    let project_root_str = project_root.to_string_lossy();
    fd_args.push(&project_root_str);

    let mut fd = Command::new("fd")
        .args(&fd_args)
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to start fd command: {}. Make sure 'fd' is installed.", e))?;

    let fd_stdout = fd.stdout.take().unwrap();

    // Build preview command with size limit
    let preview_size = config.preview_max_size.unwrap_or(1048576); // Default 1MB
    let preview_cmd = format!(
        "head -c {} {{}} 2>/dev/null || echo '[Binary file or access denied]'",
        preview_size
    );

    let fzf = Command::new("fzf")
        .args(&[
            "--bind", "ctrl-u:preview-page-up,ctrl-d:preview-page-down",
            "--layout=reverse",
            "--border",
            "--info=inline",
            "--prompt", "Project File: ",
            "--preview", &preview_cmd,
            "--preview-window", "right:50%:wrap",
        ])
        .stdin(fd_stdout)
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to start fzf command: {}. Make sure 'fzf' is installed.", e))?;

    let fzf_output = fzf.wait_with_output()
        .map_err(|e| format!("Failed to get fzf output: {}", e))?;

    let _ = fd.wait();

    if fzf_output.status.success() && !fzf_output.stdout.is_empty() {
        let selected_file_raw = String::from_utf8_lossy(&fzf_output.stdout);
        let selected_file = selected_file_raw.trim();

        if !selected_file.is_empty() {
            println!("Selected: {}", selected_file);

            let editor = if let Some(ref configured_editor) = config.editor {
                configured_editor.clone()
            } else if let Ok(env_editor) = std::env::var("EDITOR") {
                env_editor
            } else {
                "cat".to_string()
            };

            let status = Command::new(&editor)
                .arg(selected_file)
                .status();

            match status {
                Ok(_) => {},
                Err(e) => eprintln!("Failed to open file with {}: {}", editor, e),
            }
        }
    } else if !fzf_output.status.success() {
        // User canceled (Ctrl+C), exit gracefully
        return Ok(());
    } else {
        println!("No file selected.");
    }

    Ok(())
}

/// Find the project root by walking up directories looking for project markers
fn find_project_root(config: &Config) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let project_markers = config.get_project_markers();
    let current_dir = env::current_dir()
        .map_err(|e| format!("Failed to get current directory: {}", e))?;

    let mut path = current_dir.as_path();

    loop {
        // Check if any project markers exist in the current directory
        for marker in &project_markers {
            let marker_path = path.join(marker);
            if marker_path.exists() {
                return Ok(path.to_path_buf());
            }
        }

        // Move to parent directory
        match path.parent() {
            Some(parent) => path = parent,
            None => break,
        }
    }

    // If no project root found, use current directory
    Ok(current_dir)
}
