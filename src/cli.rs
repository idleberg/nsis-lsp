use clap::Parser;

// The server speaks LSP over stdio and takes no runtime configuration from the
// command line — settings arrive via `initializationOptions`. Parsing exists so
// that `--version` and `--help` behave like any other Rust binary.
//
// Note: use `//` and not `///` here. Doc comments become clap's `long_about`,
// which would put these implementation notes into user-facing `--help` output.
//
// Both flags are accepted and ignored: clients pass them by convention, and
// rejecting them would keep the server from starting. A client may add its own
// `--stdio` to one the user configured, so repeating a flag is not an error.
#[derive(Debug, Parser)]
#[command(
	name = env!("CARGO_PKG_NAME"),
	version,
	about = env!("CARGO_PKG_DESCRIPTION"),
	args_override_self = true
)]
pub struct Cli {
	#[arg(
		long,
		help = "Communicate over stdio (always the case, accepted for compatibility)"
	)]
	stdio: bool,

	// There is no need to watch this process: when the editor dies, stdin
	// closes and the message loop ends.
	#[arg(
		long = "clientProcessId",
		value_name = "PID",
		help = "Process ID of the client (ignored, accepted for compatibility)"
	)]
	client_process_id: Option<u32>,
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
}
