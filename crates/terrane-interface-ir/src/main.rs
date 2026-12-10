use std::error::Error;
use std::fs::File;
use std::io::{self, BufReader, Write};
use std::path::Path;
use terrane_interface_ir::{
    project_rustdoc, read_artifact, read_terrane, render_terrane, write_artifact,
};

const USAGE: &str = "usage:\n  terrane-interface-ir from-terrane <interface.trn>\n  terrane-interface-ir to-terrane <interface.json>\n  terrane-interface-ir from-rustdoc <rustdoc.json> <namespace> [--allow-gaps]\n\nWrites to stdout. Rustdoc conversion reports gaps on stderr and refuses partial output unless --allow-gaps is given.";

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
        [cmd, input, namespace, options @ ..]
            if cmd == "from-rustdoc" && (options.is_empty() || options == ["--allow-gaps"]) =>
        {
            let doc = serde_json::from_reader(BufReader::new(File::open(Path::new(input))?))?;
            let projection = project_rustdoc(&doc, namespace)?;
            if !projection.gaps.is_empty() {
                let mut stderr = io::stderr().lock();
                serde_json::to_writer_pretty(&mut stderr, &projection.gaps)?;
                writeln!(stderr)?;
                if options.is_empty() {
                    return Err("surface is partial; no interface written".into());
                }
            }
            Ok(write_artifact(&projection.interface)?)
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
