use clap::Parser;

// The server speaks LSP over stdio and takes no runtime configuration from the
// command line — settings arrive via `initializationOptions`. Parsing exists for
// `--version`, `--help` and `--check`, none of which start a server.
//
// Note: use `//` and not `///` here. Doc comments become clap's `long_about`,
// which would put these implementation notes into user-facing `--help` output.
//
// `--stdio` and `--clientProcessId` are accepted and ignored: clients pass them
// by convention, and rejecting them would keep the server from starting. A client
// may add its own `--stdio` to one the user configured, so repeating either is
// not an error. That is set per flag because `--check` has to refuse a second
// file rather than skip the first.
#[derive(Debug, Parser)]
#[command(
	name = env!("CARGO_PKG_NAME"),
	version,
	about = env!("CARGO_PKG_DESCRIPTION")
)]
pub struct Cli {
	#[arg(
		long,
		overrides_with = "stdio",
		help = "Communicate over stdio (always the case, accepted for compatibility)"
	)]
	stdio: bool,

	// There is no need to watch this process: when the editor dies, stdin
	// closes and the message loop ends.
	#[arg(
		long = "clientProcessId",
		value_name = "PID",
		overrides_with = "client_process_id",
		help = "Process ID of the client (ignored, accepted for compatibility)"
	)]
	client_process_id: Option<u32>,

	#[arg(
		long,
		value_name = "FILE",
		help = "Print the diagnostics for a script and exit"
	)]
	pub check: Option<String>,
}

#[cfg(test)]
mod tests {
	use super::*;
	use clap::CommandFactory;

	#[test]
	fn cli_definition_is_valid() {
		Cli::command().debug_assert();
	}

	#[test]
	fn flags_are_optional() {
		assert!(Cli::try_parse_from(["nsis-lsp"]).is_ok());
	}

	#[test]
	fn flags_passed_by_clients_are_accepted() {
		let cli = Cli::try_parse_from(["nsis-lsp", "--stdio", "--clientProcessId=42"]).unwrap();

		assert!(cli.stdio);
		assert_eq!(cli.client_process_id, Some(42));
		assert!(Cli::try_parse_from(["nsis-lsp", "--clientProcessId", "42"]).is_ok());
	}

	#[test]
	fn repeated_flags_are_accepted() {
		assert!(Cli::try_parse_from(["nsis-lsp", "--stdio", "--stdio"]).is_ok());
	}

	#[test]
	fn unknown_flags_are_rejected() {
		assert!(Cli::try_parse_from(["nsis-lsp", "--socket=6009"]).is_err());
	}

	#[test]
	fn check_takes_the_script_to_check() {
		let cli = Cli::try_parse_from(["nsis-lsp", "--check", "installer.nsi"]).unwrap();

		assert_eq!(cli.check.as_deref(), Some("installer.nsi"));
	}

	#[test]
	fn check_without_a_file_is_rejected() {
		assert!(Cli::try_parse_from(["nsis-lsp", "--check"]).is_err());
	}

	/// Taking the last one would pass a script nobody looked at.
	#[test]
	fn check_takes_no_second_script() {
		let repeated = ["nsis-lsp", "--check", "a.nsi", "--check", "b.nsi"];

		assert!(Cli::try_parse_from(repeated).is_err());
		assert!(Cli::try_parse_from(["nsis-lsp", "--check", "a.nsi", "b.nsi"]).is_err());
	}
}
