use crate::cli::{Cli, Mode};
use std::io::{self, BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;

/// Bridge to execute the Python implementation using uv
pub fn run_python_benchmark(cli: &Cli) -> io::Result<()> {
    let mut args: Vec<String> = vec![
        "run".to_string(),
        "python".to_string(),
        "-m".to_string(),
        "LLMServeGauge.main".to_string(),
    ];

    match &cli.mode {
        Mode::Ollama(ollama_args) => {
            args.push("ollama".to_string());
            args.push("--model".to_string());
            args.push(ollama_args.model.clone());

            args.push("--requests".to_string());
            args.push(ollama_args.requests.to_string());

            if let Some(prompt) = &ollama_args.prompt {
                args.push("--prompt".to_string());
                args.push(prompt.clone());
            }

            if let Some(url) = &ollama_args.url {
                args.push("--url".to_string());
                args.push(url.clone());
            }

            append_shared_args(
                &mut args,
                ollama_args.concurrency,
                ollama_args.sweep,
                &ollama_args.concurrency_levels,
                ollama_args.plot,
            );
        }
        Mode::Openai(openai_args) => {
            args.push("openai".to_string());
            args.push("--url".to_string());
            args.push(openai_args.url.clone());

            if let Some(model) = &openai_args.model {
                args.push("--model".to_string());
                args.push(model.clone());
            }

            args.push("--requests".to_string());
            args.push(openai_args.requests.to_string());

            if let Some(prompt) = &openai_args.prompt {
                args.push("--prompt".to_string());
                args.push(prompt.clone());
            }

            append_shared_args(
                &mut args,
                openai_args.concurrency,
                openai_args.sweep,
                &openai_args.concurrency_levels,
                openai_args.plot,
            );
        }
    }

    println!("Bridging to Python implementation...");
    println!("   Command: uv {}", args.join(" "));

    let python_dir = Path::new("python");
    if !python_dir.exists() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "Could not find 'python' directory. Please run from project root.",
        ));
    }

    let mut child = Command::new("uv")
        .args(&args)
        .current_dir(python_dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    let stdout = child.stdout.take().expect("Failed to open stdout");
    let stderr = child.stderr.take().expect("Failed to open stderr");

    let stdout_handle = thread::spawn(move || {
        let reader = BufReader::new(stdout);
        for l in reader.lines().map_while(Result::ok) {
            println!("{}", l);
        }
    });

    let stderr_handle = thread::spawn(move || {
        let reader = BufReader::new(stderr);
        for l in reader.lines().map_while(Result::ok) {
            eprintln!("{}", l);
        }
    });

    let status = child.wait()?;
    stdout_handle.join().unwrap();
    stderr_handle.join().unwrap();

    if !status.success() {
        return Err(io::Error::other("Python benchmark failed"));
    }

    Ok(())
}

fn append_shared_args(
    args: &mut Vec<String>,
    concurrency: usize,
    sweep: bool,
    concurrency_levels: &str,
    plot: bool,
) {
    if sweep {
        args.push("--sweep".to_string());
        args.push("--concurrency-levels".to_string());
        args.push(concurrency_levels.to_string());
        if plot {
            args.push("--plot".to_string());
        }
    } else {
        args.push("--concurrency".to_string());
        args.push(concurrency.to_string());
    }
}
