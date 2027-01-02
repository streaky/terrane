use std::ffi::OsString;
use std::path::Path;
use std::process::ExitCode;

use terrane_compiler::shared_cache::project::{self, Action, Category, Group, Report, Usage};
use terrane_compiler::shared_cache::{Maintenance, maintain};

use super::CliFailure;

pub(super) fn run(arguments: &[OsString]) -> Result<ExitCode, CliFailure> {
    // Only the exact, unqualified spelling can run a global clean. Malformed
    // project options must not fall back to the user cache.
    let action = match arguments {
        [command] if command == "info" => Maintenance::Info,
        [command] if command == "gc" => Maintenance::Gc,
        [command] if command == "clean" => Maintenance::Clean,
        [command, flag] if command == "gc" && flag == "--if-due" => Maintenance::GcIfDue,
        [command, options @ ..] if command == "info" || command == "clean" => {
            return run_project(command == "clean", options);
        }
        _ => return Err(CliFailure::usage()),
    };
    let report = maintain(action)
        .map_err(|error| CliFailure::backend(format!("cannot access Terrane cache: {error}")))?;
    if action == Maintenance::GcIfDue {
        return Ok(ExitCode::SUCCESS);
    }
    println!("cache: {}", report.directory.display());
    for (kind, (entries, bytes)) in report.usage {
        println!("{kind}: {entries} entries, {bytes} bytes");
    }
    if action != Maintenance::Info {
        println!(
            "removed {} entries, freed {} bytes, skipped {} busy",
            report.removed, report.freed, report.busy
        );
    }
    Ok(ExitCode::SUCCESS)
}

fn run_project(clean: bool, arguments: &[OsString]) -> Result<ExitCode, CliFailure> {
    let mut project = false;
    let mut preview = false;
    let mut path = None;
    for arg in arguments {
        if arg == "--project" && !project {
            project = true;
        } else if arg == "--dry-run" && clean && !preview {
            preview = true;
        } else if project
            && path.is_none()
            && !arg.is_empty()
            && !arg.as_encoded_bytes().starts_with(b"-")
        {
            path = Some(Path::new(arg));
        } else {
            return Err(CliFailure::usage());
        }
    }
    if !project {
        return Err(CliFailure::usage());
    }
    let input = path.unwrap_or_else(|| Path::new("."));
    let action = if !clean {
        Action::Info
    } else if preview {
        Action::Preview
    } else {
        Action::Clean
    };
    let report = project::maintain(input, action).map_err(|error| {
        CliFailure::package(format!(
            "cannot inspect project {}: {error}",
            input.display()
        ))
    })?;
    println!("project: {}", report.project.display());
    if clean {
        let verb = if preview { "would remove" } else { "removed" };
        println!("{verb} {}", usage(&report.selected));
        for (reason, selection) in &report.selections {
            show_group(reason, selection);
        }
        println!(
            "kept published outputs, generated workspaces, history, locks, offline sources and shared storage"
        );
    } else {
        show_info(&report);
    }
    for (reason, (count, path)) in &report.skipped {
        println!(
            "skipped {count}: {reason} (e.g. .trn/{})",
            path.to_string_lossy().escape_debug()
        );
    }
    println!(
        "Allocated bytes count hard links once; shared extents and filesystem metadata can change actual space freed."
    );
    Ok(ExitCode::SUCCESS)
}

fn usage(value: &Usage) -> String {
    let noun = if value.files == 1 { "file" } else { "files" };
    format!(
        "{} {noun}, {} allocated bytes, {} logical bytes",
        value.files, value.allocated, value.logical
    )
}

fn show_group(reason: &str, group: &Group) {
    println!(
        "  {reason}: {} (e.g. .trn/{})",
        usage(&group.usage),
        group.example.to_string_lossy().escape_debug()
    );
}

fn show_info(report: &Report) {
    for (class, name) in [
        (Category::Deliverable, "published artifacts"),
        (Category::Rebuildable, "rebuildable local work"),
        (Category::Protected, "protected local data"),
        (Category::Legacy, "recognized legacy data"),
        (Category::Unclassified, "unclassified files"),
    ] {
        println!(
            "{name}: {}",
            usage(report.local.get(&class).unwrap_or(&Usage::default()))
        );
        for ((group, reason), detail) in &report.details {
            if *group == class {
                show_group(reason, detail);
            }
        }
    }
    println!("cache: {}", report.cache.display());
    println!(
        "referenced shared storage: {} (observed entries, not exclusively reclaimable)",
        usage(&report.referenced)
    );
    for (kind, (entries, size)) in &report.shared {
        let noun = if *entries == 1 { "entry" } else { "entries" };
        println!("  {kind}: {entries} {noun}, {}", usage(size));
    }
    if report.unavailable != 0 {
        println!(
            "{} busy or inaccessible shared entries; shared total is partial",
            report.unavailable
        );
    }
}
