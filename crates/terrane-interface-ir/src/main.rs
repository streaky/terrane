use std::error::Error;
use std::io::{self, Write};
use terrane_interface_ir::{
    RustdocDependency, project_rustdoc_with_dependencies, read_artifact, read_terrane,
    render_terrane, write_artifact,
};

const USAGE: &str = "usage:\n  terrane-interface-ir from-terrane <interface.trn>\n  terrane-interface-ir to-terrane <interface.ir.yaml>\n  terrane-interface-ir from-rustdoc <rustdoc.json> <namespace> [--dependency <crate-id> <rustdoc.json> <absolute-namespace|->]... [--allow-gaps] [--requirements <requirements.yaml>]\n\nUse - for a dependency that callers cannot name directly. Rustdoc input is JSON. Interface artifacts, native requirements and gap reports are YAML. Gap reports go to stderr; partial projection requires --allow-gaps.";

fn convert(args: &[String]) -> Result<String, Box<dyn Error>> {
    match args {
        [cmd, input] if cmd == "from-terrane" => {
            let ir = read_terrane(&std::fs::read_to_string(input)?)?;
            Ok(write_artifact(&ir)?)
        }
        [cmd, input] if cmd == "to-terrane" => {
            let ir = read_artifact(&std::fs::read_to_string(input)?)?;
            Ok(render_terrane(&ir)?)
        }
        [cmd, input, namespace, mut_options @ ..] if cmd == "from-rustdoc" => {
            let doc = terrane_rust_analysis::parse_rustdoc(
                input,
                &std::fs::read(input)?,
                terrane_rust_analysis::RUSTDOC_TOOLCHAIN,
            )?;
            let mut options = mut_options;
            let mut dependencies = Vec::new();
            let mut allow_gaps = false;
            let mut requirements_path = None;
            while !options.is_empty() {
                match options {
                    [flag, rest @ ..] if flag == "--allow-gaps" && !allow_gaps => {
                        allow_gaps = true;
                        options = rest;
                    }
                    [flag, path, rest @ ..]
                        if flag == "--requirements" && requirements_path.is_none() =>
                    {
                        requirements_path = Some(path);
                        options = rest;
                    }
                    [flag, id, path, ns, rest @ ..] if flag == "--dependency" => {
                        dependencies.push(RustdocDependency {
                            crate_id: id.parse()?,
                            document: terrane_rust_analysis::parse_rustdoc(
                                path,
                                &std::fs::read(path)?,
                                terrane_rust_analysis::RUSTDOC_TOOLCHAIN,
                            )?,
                            namespace: (ns != "-").then(|| ns.clone()),
                        });
                        options = rest;
                    }
                    _ => return Err(USAGE.into()),
                }
            }
            let projection = project_rustdoc_with_dependencies(&doc, namespace, &dependencies)?;
            if !projection.gaps.is_empty() {
                let mut stderr = io::stderr().lock();
                stderr.write_all(
                    terrane_interface_ir::write_gap_report(&projection.gaps)?.as_bytes(),
                )?;
                if !allow_gaps {
                    return Err("# surface is partial; no interface written".into());
                }
            }
            let interface = write_artifact(&projection.interface)?;
            if let Some(path) = requirements_path {
                std::fs::write(
                    path,
                    terrane_interface_ir::write_native_requirements(&projection.requirements)?,
                )?;
            }
            Ok(interface)
        }
        _ => Err(USAGE.into()),
    }
}

fn main() -> std::process::ExitCode {
    use std::process::ExitCode;
    let args: Vec<_> = std::env::args().skip(1).collect();
    if matches!(args.as_slice(), [s] if s == "--help" || s == "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    match convert(&args).and_then(|out| {
        let mut stdout = io::stdout().lock();
        stdout.write_all(out.as_bytes())?;
        if !out.ends_with('\n') {
            stdout.write_all(b"\n")?;
        }
        Ok(())
    }) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
