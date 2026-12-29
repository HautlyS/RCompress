use clap::{Parser, Subcommand};
use colored::*;
use indicatif::{ProgressBar, ProgressStyle};
use rcompress_core::*;
use std::io::{self, Write};
use std::path::Path;

#[derive(Parser)]
#[command(name = "RCompress")]
#[command(about = "Powerful media compression tool", version = "0.4.0")]
#[command(long_about = "
🗜️  RCompress - Fast Media Compression

QUICK START:
  rcompress                    # Interactive mode
  rcompress -i ./photos        # Compress directory
  rcompress -i image.jpg       # Compress single file

EXAMPLES:
  rcompress -i ./photos --recursive --keep
  rcompress -i ./photos -q 90 -f webp --parallel
  rcompress presets            # Show quality presets
")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    /// Input file or directory path
    #[arg(short, long, help = "Path to file or directory to compress")]
    input: Option<String>,

    /// Output directory (default: alongside originals)
    #[arg(short, long, help = "Custom output directory")]
    output: Option<String>,

    /// Compression quality (10-100)
    #[arg(
        short,
        long,
        default_value = "80",
        help = "Quality level (10-100, higher = better)"
    )]
    quality: u8,

    /// Output format
    #[arg(short, long, value_parser = ["webp", "avif", "jpeg", "png"], default_value = "webp", help = "Target format")]
    format: String,

    /// Overwrite original files
    #[arg(long, conflicts_with = "keep", help = "Replace original files")]
    overwrite: bool,

    /// Keep in 'compressed' subfolder
    #[arg(
        long,
        conflicts_with = "overwrite",
        help = "Save to 'compressed' subfolder"
    )]
    keep: bool,

    /// Use parallel processing
    #[arg(long, help = "Enable multi-threaded compression")]
    parallel: bool,

    /// Scan subdirectories
    #[arg(short, long, help = "Process subdirectories recursively")]
    recursive: bool,

    /// Maximum width (resize if larger)
    #[arg(long, help = "Max width in pixels")]
    max_width: Option<u32>,

    /// Maximum height (resize if larger)
    #[arg(long, help = "Max height in pixels")]
    max_height: Option<u32>,

    /// Remove EXIF metadata
    #[arg(long, help = "Strip metadata from images")]
    strip_metadata: bool,

    /// Show detailed progress
    #[arg(short, long, help = "Verbose output")]
    verbose: bool,
}

#[derive(Subcommand)]
enum Commands {
    /// Compress files in a directory
    Compress {
        /// Directory path
        path: String,
    },
    /// Show available quality presets
    Presets,
    /// Show directory statistics
    Stats {
        /// Directory path
        path: String,
    },
}

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let cli = Cli::parse();

    match &cli.command {
        Some(Commands::Presets) => {
            show_presets();
            Ok(())
        }
        Some(Commands::Stats { path }) => show_stats(path, cli.recursive),
        Some(Commands::Compress { path }) => {
            if Path::new(path).is_dir() {
                compress_directory(path, &cli)
            } else {
                compress_file(path, &cli)
            }
        }
        None => {
            if let Some(ref input) = cli.input {
                if Path::new(input).is_dir() {
                    compress_directory(input, &cli)?;
                } else {
                    compress_file(input, &cli)?;
                }
                Ok(())
            } else {
                interactive_mode()
            }
        }
    }
}

fn interactive_mode() -> anyhow::Result<()> {
    println!("\n{}", "🗜️  RCompress - Interactive Mode".cyan().bold());
    println!("{}", "═══════════════════════════════════".cyan());

    loop {
        println!("\n{}", "Select an option:".yellow());
        println!("  {} Compress directory", "1.".bold());
        println!("  {} Compress single file", "2.".bold());
        println!("  {} Show presets", "3.".bold());
        println!("  {} Show directory stats", "4.".bold());
        println!("  {} Exit", "5.".bold());

        print!("\n{} ", "Choice [1-5]:".green());
        io::stdout().flush()?;

        let mut choice = String::new();
        io::stdin().read_line(&mut choice)?;

        match choice.trim() {
            "1" => interactive_compress_dir()?,
            "2" => interactive_compress_file()?,
            "3" => show_presets(),
            "4" => interactive_stats()?,
            "5" => {
                println!("{}", "\n👋 Goodbye!".cyan());
                break;
            }
            _ => println!("{}", "Invalid choice!".red()),
        }
    }

    Ok(())
}

fn interactive_compress_dir() -> anyhow::Result<()> {
    print!("\n{} ", "📁 Directory path (or '.' for current):".cyan());
    io::stdout().flush()?;
    let mut path = String::new();
    io::stdin().read_line(&mut path)?;
    let path = path.trim();

    if path.is_empty() {
        println!("{}", "Cancelled.".yellow());
        return Ok(());
    }

    print!("{} ", "🔄 Recursive? [y/N]:".cyan());
    io::stdout().flush()?;
    let mut recursive = String::new();
    io::stdin().read_line(&mut recursive)?;
    let recursive = recursive.trim().eq_ignore_ascii_case("y");

    print!("{} ", "⚙️  Quality [10-100, default 80]:".cyan());
    io::stdout().flush()?;
    let mut quality = String::new();
    io::stdin().read_line(&mut quality)?;
    let quality: u8 = quality.trim().parse().unwrap_or(80).clamp(10, 100);

    print!(
        "{} ",
        "📄 Format [webp/avif/jpeg/png, default webp]:".cyan()
    );
    io::stdout().flush()?;
    let mut format = String::new();
    io::stdin().read_line(&mut format)?;
    let format = format.trim();
    let format = if format.is_empty() { "webp" } else { format };

    print!("{} ", "💾 Keep in 'compressed' subfolder? [Y/n]:".cyan());
    io::stdout().flush()?;
    let mut keep = String::new();
    io::stdin().read_line(&mut keep)?;
    let keep = !keep.trim().eq_ignore_ascii_case("n");

    let cli = Cli {
        command: None,
        input: Some(path.to_string()),
        output: None,
        quality,
        format: format.to_string(),
        overwrite: false,
        keep,
        parallel: true,
        recursive,
        max_width: None,
        max_height: None,
        strip_metadata: true,
        verbose: false,
    };

    compress_directory(path, &cli)
}

fn interactive_compress_file() -> anyhow::Result<()> {
    print!("\n{} ", "📄 File path:".cyan());
    io::stdout().flush()?;
    let mut path = String::new();
    io::stdin().read_line(&mut path)?;
    let path = path.trim();

    if path.is_empty() {
        println!("{}", "Cancelled.".yellow());
        return Ok(());
    }

    print!("{} ", "⚙️  Quality [10-100, default 80]:".cyan());
    io::stdout().flush()?;
    let mut quality = String::new();
    io::stdin().read_line(&mut quality)?;
    let quality: u8 = quality.trim().parse().unwrap_or(80).clamp(10, 100);

    let cli = Cli {
        command: None,
        input: Some(path.to_string()),
        output: None,
        quality,
        format: "webp".to_string(),
        overwrite: false,
        keep: true,
        parallel: false,
        recursive: false,
        max_width: None,
        max_height: None,
        strip_metadata: true,
        verbose: false,
    };

    compress_file(path, &cli)
}

fn interactive_stats() -> anyhow::Result<()> {
    print!("\n{} ", "📁 Directory path:".cyan());
    io::stdout().flush()?;
    let mut path = String::new();
    io::stdin().read_line(&mut path)?;
    let path = path.trim();

    if !path.is_empty() {
        show_stats(path, false)?;
    }

    Ok(())
}

fn compress_file(file_path: &str, cli: &Cli) -> anyhow::Result<()> {
    let handler = FileHandler::new();
    let engine = CompressionEngine::new();

    println!("\n{}", "=== RCompress ===".cyan().bold());

    let media_file = handler.scan_file(file_path)?;

    println!("📁 File: {}", media_file.filename.yellow());
    println!("📊 Size: {}", format_size(media_file.size_bytes).bold());

    let target_format = parse_format(&cli.format);
    let settings = build_settings(cli, target_format);

    let spinner = ProgressBar::new_spinner();
    spinner.set_message("Compressing...");

    let results = engine.compress_batch(vec![media_file], &settings)?;
    spinner.finish_and_clear();

    if let Some(result) = results.first() {
        if result.success {
            println!("\n✅ {}", "Success!".green().bold());
            println!(
                "📊 Compressed: {}",
                format_size(result.compressed_size).bold()
            );
            println!(
                "💾 Saved: {} ({:.1}%)",
                format_size(result.size_saved()).green(),
                result.compression_ratio
            );
        } else {
            println!("\n❌ {}", "Failed!".red().bold());
            if let Some(err) = &result.error_message {
                println!("Error: {}", err.red());
            }
        }
    }

    Ok(())
}

fn compress_directory(dir_path: &str, cli: &Cli) -> anyhow::Result<()> {
    let handler = FileHandler::new();
    let engine = CompressionEngine::new();

    println!("\n{}", "=== RCompress - Batch ===".cyan().bold());
    println!("📁 Directory: {}", dir_path.yellow());

    let files = if cli.recursive {
        handler.scan_directory_recursive(dir_path, 10)?
    } else {
        handler.scan_directory(dir_path)?
    };

    if files.is_empty() {
        println!("{}", "No files found!".yellow());
        return Ok(());
    }

    println!("📊 Found {} files", files.len().to_string().bold());

    // Show mode
    if cli.overwrite {
        println!("⚠️  Mode: {}", "Overwrite originals".yellow());
    } else if cli.keep {
        println!("📂 Mode: {}", "Keep in 'compressed' subfolder".green());
    } else {
        println!("📂 Mode: {}", "Save alongside originals".cyan());
    }
    println!();

    let target_format = parse_format(&cli.format);
    let settings = build_settings(cli, target_format);

    let results = if cli.verbose {
        // Verbose mode - show each file
        let mut results = Vec::with_capacity(files.len());
        for (i, file) in files.into_iter().enumerate() {
            print!(
                "[{}/{}] {} ",
                i + 1,
                results.capacity(),
                file.filename.cyan()
            );
            print!("({}) ", format_size(file.size_bytes).dimmed());

            let result = engine.compress_batch(vec![file], &settings)?;

            if let Some(r) = result.into_iter().next() {
                if r.success {
                    println!(
                        "✅ {} {}",
                        format_size(r.compressed_size).green(),
                        format!("(-{:.1}%)", r.compression_ratio).green()
                    );
                } else {
                    println!(
                        "❌ {}",
                        r.error_message
                            .as_ref()
                            .unwrap_or(&"Failed".to_string())
                            .red()
                    );
                }
                results.push(r);
            }
        }
        results
    } else {
        // Progress bar mode
        let progress = ProgressBar::new(files.len() as u64);
        progress.set_style(
            ProgressStyle::default_bar()
                .template("{spinner:.green} [{bar:40.cyan/blue}] {pos}/{len} {msg}")
                .unwrap()
                .progress_chars("=>-"),
        );

        let results = engine.compress_batch(files, &settings)?;
        progress.finish_and_clear();
        results
    };

    let stats = CompressionStats::from_results(&results);

    println!("\n{}", "=== Summary ===".cyan().bold());
    println!("Total: {}", stats.total_files);
    println!(
        "Success: {} ({:.1}%)",
        stats.successful_compressions.to_string().green(),
        stats.success_rate()
    );
    println!("Failed: {}", stats.failed_compressions.to_string().red());
    println!(
        "Saved: {} ({:.1}%)",
        format_size(stats.total_saved()).green().bold(),
        stats.average_compression_ratio()
    );

    Ok(())
}

fn show_presets() {
    println!("\n{}", "=== Presets ===".cyan().bold());
    for preset in CompressionPreset::all_presets() {
        println!("\n📌 {}", preset.name.yellow().bold());
        println!("   Quality: {}%", preset.quality);
        println!("   Format: {}", preset.target_format);
    }
    println!();
}

fn show_stats(dir_path: &str, recursive: bool) -> anyhow::Result<()> {
    let handler = FileHandler::new();
    let files = if recursive {
        handler.scan_directory_recursive(dir_path, 10)?
    } else {
        handler.scan_directory(dir_path)?
    };

    if files.is_empty() {
        println!("{}", "No files found!".yellow());
        return Ok(());
    }

    let total_size: u64 = files.iter().map(|f| f.size_bytes).sum();

    println!("\n{}", "=== Stats ===".cyan().bold());
    println!("Files: {}", files.len().to_string().bold());
    println!("Total Size: {}", format_size(total_size).bold());

    Ok(())
}

fn parse_format(format: &str) -> TargetFormat {
    match format {
        "webp" => TargetFormat::WebP,
        "avif" => TargetFormat::AVIF,
        "jpeg" => TargetFormat::JPEG,
        "png" => TargetFormat::PNG,
        _ => TargetFormat::WebP,
    }
}

fn build_settings(cli: &Cli, target_format: TargetFormat) -> CompressionSettings {
    let output_folder = if cli.keep {
        // Create 'compressed' subfolder
        cli.input
            .as_ref()
            .map(|p| {
                let path = std::path::Path::new(p);
                if path.is_dir() {
                    path.join("compressed").to_string_lossy().to_string()
                } else {
                    path.parent()
                        .unwrap_or(std::path::Path::new("."))
                        .join("compressed")
                        .to_string_lossy()
                        .to_string()
                }
            })
            .or_else(|| cli.output.clone())
    } else {
        cli.output.clone()
    };

    CompressionSettings {
        quality: cli.quality,
        target_format,
        overwrite_original: cli.overwrite,
        create_backup: false,
        output_folder,
        adaptive_compression: true,
        max_width: cli.max_width,
        max_height: cli.max_height,
        strip_metadata: cli.strip_metadata,
        use_parallel: cli.parallel,
        keep_in_subfolder: cli.keep,
    }
}

fn format_size(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB"];
    let mut size = bytes as f64;
    let mut unit_index = 0;

    while size >= 1024.0 && unit_index < UNITS.len() - 1 {
        size /= 1024.0;
        unit_index += 1;
    }

    format!("{:.2} {}", size, UNITS[unit_index])
}
