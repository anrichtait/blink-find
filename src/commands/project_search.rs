use std::process::{Command, Stdio};
use std::path::{Path, PathBuf};
use std::env;
use crate::config::Config;

/// Project Search - Search for content within the current project scope
/// Determines project root by walking up directories to find project markers
pub fn run(config: &Config, pattern: Option<&str>) -> Result<(), Box<dyn std::error::Error>> {
    // Find the project root directory
    let project_root = find_project_root(config)?;

    println!("Searching in project: {}", project_root.display());

    let mut rg_args = vec!["--line-number", "--with-filename", "--color", "always", "--word-regexp"];

    // Store formatted exclude patterns so they live long enough
    let exclude_patterns: Vec<String> = config.exclude.iter()
        .map(|exclude| format!("!{}", exclude))
        .collect();

    // Add exclusion patterns
    for exclude_pattern in &exclude_patterns {
        rg_args.push("--glob");
        rg_args.push(exclude_pattern);
    }

    // Set max depth if configured
    let depth_str;
    if let Some(depth) = config.max_depth {
        rg_args.push("--max-depth");
        depth_str = depth.to_string();
        rg_args.push(&depth_str);
    }

    // Add pattern to search for
    let search_pattern = pattern.unwrap_or(".");
    rg_args.push(search_pattern);

    // Search only in the project root
    let project_root_str = project_root.to_string_lossy();
    rg_args.push(&project_root_str);

    let mut rg = Command::new("rg")
        .args(&rg_args)
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to start ripgrep command: {}. Make sure 'rg' (ripgrep) is installed.", e))?;

    let rg_stdout = rg.stdout.take().unwrap();

    let fzf = Command::new("fzf")
        .args(&[
            "--ansi",
            "--bind", "ctrl-u:preview-page-up,ctrl-d:preview-page-down",
            "--layout=reverse",
            "--border",
            "--info=inline",
            "--prompt", "Project Search: ",
            "--delimiter", ":",
        ])
        .stdin(rg_stdout)
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to start fzf command: {}. Make sure 'fzf' is installed.", e))?;

    let fzf_output = fzf.wait_with_output()
        .map_err(|e| format!("Failed to get fzf output: {}", e))?;

    let _ = rg.wait();

    if fzf_output.status.success() && !fzf_output.stdout.is_empty() {
        let selected_raw = String::from_utf8_lossy(&fzf_output.stdout);
        let selected = selected_raw.trim();

        if !selected.is_empty() {
            // Parse the selected result (format: filename:line_number:content)
            if let Some((file_and_line, _)) = selected.split_once(':') {
                if let Some((filename, line_num)) = file_and_line.rsplit_once(':') {
                    println!("Selected: {}:{}", filename, line_num);

                    let editor = if let Some(ref configured_editor) = config.editor {
                        configured_editor.clone()
                    } else if let Ok(env_editor) = std::env::var("EDITOR") {
                        env_editor
                    } else {
                        "cat".to_string()
                    };

                    // Store formatted strings for editor arguments
                    let vim_line_arg = format!("+{}", line_num);
                    let vscode_goto_arg = format!("{}:{}", filename, line_num);

                    // Try to open with line number support for common editors
                    let status = if editor.contains("vim") || editor.contains("nvim") {
                        Command::new(&editor).args(&[&vim_line_arg, filename]).status()
                    } else if editor.contains("code") {
                        Command::new(&editor).args(&["--goto", &vscode_goto_arg]).status()
                    } else {
                        Command::new(&editor).arg(filename).status()
                    };

                    match status {
                        Ok(_) => {},
                        Err(e) => eprintln!("Failed to open file with {}: {}", editor, e),
                    }
                }
            }
        }
    } else if !fzf_output.status.success() {
        // User canceled (Ctrl+C), exit gracefully
        return Ok(());
    } else {
        println!("No match selected.");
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
