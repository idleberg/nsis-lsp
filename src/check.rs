//! The one-shot check behind `--check`: what an editor would show for a script,
//! printed to a terminal instead.

use std::io::Write;

use lsp_types::{Diagnostic, DiagnosticSeverity};

use crate::compiler;
use crate::deprecation;
use crate::diagnostics;
use crate::settings::LspState;

const CLEAN: i32 = 0;
const PROBLEMS: i32 = 1;
const INCOMPLETE: i32 = 2;

/// Check the script at `file` and return the exit code that sums it up.
pub fn run(file: &str, state: &LspState, stdout: &mut impl Write, stderr: &mut impl Write) -> i32 {
	let text = match std::fs::read(file) {
		Ok(bytes) => decode(&bytes),
		Err(error) => {
			writeln!(stderr, "Can't read {file}: {error}").ok();
			return INCOMPLETE;
		}
	};
	let mut diagnostics = deprecation::scan(&text);

	let compiled = match &state.makensis_path {
		Some(path) => {
			writeln!(stderr, "Using makensis: {path}").ok();
			compiler::run_makensis(path, file, &state.preprocess_mode)
		}
		None => Err("makensis not found in PATH, only deprecated commands are checked".into()),
	};

	let mut complete = true;
	match compiled {
		Ok(output) => {
			let found = diagnostics::from_output(&output);
			let explained = found
				.iter()
				.any(|d| d.severity == Some(DiagnosticSeverity::ERROR));
			if !output.success && !explained {
				complete = false;
				writeln!(stderr, "makensis failed without naming a line").ok();
				write!(stderr, "{}", output.stderr).ok();
			}
			diagnostics.extend(found);
		}
		Err(message) => {
			complete = false;
			writeln!(stderr, "{message}").ok();
		}
	}

	for diagnostic in &diagnostics {
		writeln!(stdout, "{}", render(file, diagnostic)).ok();
	}

	match (diagnostics.is_empty(), complete) {
		(false, _) => PROBLEMS,
		(true, false) => INCOMPLETE,
		(true, true) => CLEAN,
	}
}

/// The text of a script as `makensis` would read it, going by its byte order
/// mark. An editor hands the server decoded text, a file on disk does not.
fn decode(bytes: &[u8]) -> String {
	let utf16 = |bytes: &[u8], unit: fn([u8; 2]) -> u16| {
		let units: Vec<u16> = bytes.as_chunks().0.iter().map(|pair| unit(*pair)).collect();
		String::from_utf16_lossy(&units)
	};

	match bytes {
		[0xef, 0xbb, 0xbf, rest @ ..] => String::from_utf8_lossy(rest).into_owned(),
		[0xff, 0xfe, rest @ ..] => utf16(rest, u16::from_le_bytes),
		[0xfe, 0xff, rest @ ..] => utf16(rest, u16::from_be_bytes),
		_ => String::from_utf8_lossy(bytes).into_owned(),
	}
}

/// One line per diagnostic, in the form compilers use, so that terminals and CI
/// logs can link it. LSP counts lines and columns from 0, people from 1.
fn render(file: &str, diagnostic: &Diagnostic) -> String {
	let start = diagnostic.range.start;
	let severity = match diagnostic.severity {
		Some(DiagnosticSeverity::ERROR) => "error",
		_ => "warning",
	};
	format!(
		"{file}:{}:{}: {severity}: {}",
		start.line + 1,
		start.character + 1,
		diagnostic.message
	)
}

#[cfg(test)]
mod tests {
	use super::*;
	#[cfg(unix)]
	use crate::testing::state_with_compiler;
	use crate::testing::{ScriptFile, quiet_state};

	/// What a check of `script` prints and exits with. The path is cut out of
	/// the output, because it differs from one run to the next.
	fn check(script: &ScriptFile, state: &LspState) -> (i32, String, String) {
		let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
		let code = run(&script.path(), state, &mut stdout, &mut stderr);
		let text = |bytes| {
			String::from_utf8(bytes)
				.unwrap()
				.replace(&script.path(), "test.nsi")
		};
		(code, text(stdout), text(stderr))
	}

	/// Problems outrank gaps: a script known to be broken fails the build
	/// whatever else could not be looked at.
	#[test]
	fn a_deprecated_command_is_reported_without_a_compiler() {
		let script = ScriptFile::new("deprecated", b"Section\n\tGetFullDLLPath $0\nSectionEnd\n");

		let (code, stdout, _) = check(&script, &quiet_state());

		assert_eq!(code, 1);
		assert_eq!(
			stdout,
			"test.nsi:2:2: warning: 'GetFullDLLPath' is deprecated. It is no longer supported.\n"
		);
	}

	/// Nothing found means little when half the check never ran, so it must not
	/// pass for a clean script.
	#[test]
	fn nothing_found_without_a_compiler_is_incomplete() {
		let script = ScriptFile::new("no-compiler", b"Section\nSectionEnd\n");

		let (code, stdout, stderr) = check(&script, &quiet_state());

		assert_eq!(code, 2);
		assert_eq!(stdout, "");
		assert_eq!(
			stderr,
			"makensis not found in PATH, only deprecated commands are checked\n"
		);
	}

	#[cfg(unix)]
	#[test]
	fn a_clean_script_passes_and_names_the_compiler_on_stderr() {
		let script = ScriptFile::new("clean", b"Section\nSectionEnd\n");
		let state = state_with_compiler();

		let (code, stdout, stderr) = check(&script, &state);

		assert_eq!(code, 0);
		assert_eq!(stdout, "");
		assert_eq!(
			stderr,
			format!("Using makensis: {}\n", state.makensis_path.unwrap())
		);
	}

	#[cfg(unix)]
	#[test]
	fn a_compiler_error_is_reported_after_the_deprecations() {
		let script = ScriptFile::new(
			"compiler-error",
			b"Section\n\tGetFullDLLPath $0\nSectionEnd\n",
		)
		.rejected_with(
			"Invalid command: \"GetFullDLLPath\"\nError in script \"test.nsi\" on line 2 -- aborting creation process\n",
		);

		let (code, stdout, _) = check(&script, &state_with_compiler());

		assert_eq!(code, 1);
		assert_eq!(
			stdout,
			"test.nsi:2:2: warning: 'GetFullDLLPath' is deprecated. It is no longer supported.\n\
			 test.nsi:2:1: error: Invalid command: \"GetFullDLLPath\"\n"
		);
	}

	/// The failure is about the script as a whole, so it has no place among the
	/// diagnostics, but dropping it would leave a clean result.
	#[cfg(unix)]
	#[test]
	fn a_compiler_failure_without_a_line_is_passed_on_and_incomplete() {
		let script = ScriptFile::new("no-line", b"Section\nSectionEnd\n")
			.rejected_with("Can't open script \"test.nsi\"\n");

		let (code, stdout, stderr) = check(&script, &state_with_compiler());

		assert_eq!(code, 2);
		assert_eq!(stdout, "");
		assert!(stderr.ends_with("\nCan't open script \"test.nsi\"\n"));
	}

	#[test]
	fn a_compiler_that_does_not_start_is_incomplete() {
		let script = ScriptFile::new("no-start", b"Section\nSectionEnd\n");
		let mut state = quiet_state();
		state.makensis_path = Some("/no/such/binary/makensis".into());

		let (code, stdout, stderr) = check(&script, &state);

		assert_eq!(code, 2);
		assert_eq!(stdout, "");
		assert!(stderr.contains("\nfailed to run makensis: "));
	}

	/// The stand-in compiler accepts anything, so the exit code can only come
	/// from the script itself being out of reach.
	#[cfg(unix)]
	#[test]
	fn a_missing_script_is_incomplete() {
		let (mut stdout, mut stderr) = (Vec::new(), Vec::new());

		let code = run(
			"/no/such/test.nsi",
			&state_with_compiler(),
			&mut stdout,
			&mut stderr,
		);

		assert_eq!(code, 2);
		assert!(stdout.is_empty());
		// The reason itself is worded by the operating system.
		let stderr = String::from_utf8(stderr).unwrap();
		assert!(stderr.starts_with("Can't read /no/such/test.nsi: "));
	}

	#[test]
	fn a_deprecated_command_is_found_in_every_encoding_makensis_reads() {
		let utf16 = |to_bytes: fn(u16) -> [u8; 2]| -> Vec<u8> {
			"\u{feff}SubSection ü\r\n"
				.encode_utf16()
				.flat_map(to_bytes)
				.collect()
		};
		let encodings = [
			("utf8", "SubSection ü\r\n".as_bytes().to_vec()),
			("utf8-bom", "\u{feff}SubSection ü\r\n".as_bytes().to_vec()),
			("utf16-le", utf16(u16::to_le_bytes)),
			("utf16-be", utf16(u16::to_be_bytes)),
			("windows-1252", b"SubSection \xfc\r\n".to_vec()),
		];

		for (name, content) in encodings {
			let script = ScriptFile::new(name, &content);

			let (code, stdout, _) = check(&script, &quiet_state());

			assert_eq!(
				(code, stdout.as_str()),
				(
					1,
					"test.nsi:1:1: warning: 'SubSection' is deprecated. Use 'SectionGroup' instead.\n"
				),
				"{name}"
			);
		}
	}
}
