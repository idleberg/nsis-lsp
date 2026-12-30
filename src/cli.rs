use clap::Parser;

// The command line decides how the server and its client reach each other, and
// nothing else about a session — settings arrive via `initializationOptions`.
// `--version`, `--help` and `--check` do not start a server at all.
//
// Note: use `//` and not `///` here. Doc comments become clap's `long_about`,
// which would put these implementation notes into user-facing `--help` output.
//
// `--stdio` and `--clientProcessId` are accepted and ignored: clients pass them
// by convention, and rejecting them would keep the server from starting. A client
// may add its own `--stdio` to the flags the user configured, so repeating either
// is not an error, and neither is `--stdio` next to a socket flag. Repeating is
// allowed per flag because `--check` has to refuse a second file rather than skip
// the first.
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
		help = "Communicate over stdio (the default, unless --socket or --port is given)"
	)]
	stdio: bool,

	#[arg(
		long,
		value_name = "PORT",
		conflicts_with = "port",
		help = "Connect to a client listening on this port of 127.0.0.1"
	)]
	socket: Option<u16>,

	#[arg(
		long,
		value_name = "PORT",
		help = "Listen on this port of 127.0.0.1 and serve the first client to connect"
	)]
	port: Option<u16>,

	// There is no need to watch this process: when the editor dies, the
	// connection closes and the message loop ends.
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

/// How the server and its client reach each other.
#[derive(Debug, PartialEq)]
pub enum Transport {
	/// Over stdin and stdout.
	Stdio,
	/// Over a socket the client has opened, by connecting to this port.
	Connect(u16),
	/// Over a socket the server opens, by listening on this port.
	Listen(u16),
}

impl Cli {
	/// The one transport the flags add up to.
	pub fn transport(&self) -> Transport {
		match (self.socket, self.port) {
			(Some(port), _) => Transport::Connect(port),
			(None, Some(port)) => Transport::Listen(port),
			(None, None) => Transport::Stdio,
		}
	}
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

	fn transport(args: &[&str]) -> Transport {
		Cli::try_parse_from([&["nsis-lsp"], args].concat())
			.unwrap()
			.transport()
	}

	#[test]
	fn the_transport_is_stdio_unless_told_otherwise() {
		assert_eq!(transport(&[]), Transport::Stdio);
		assert_eq!(transport(&["--stdio"]), Transport::Stdio);
	}

	#[test]
	fn socket_connects_to_a_waiting_client() {
		assert_eq!(transport(&["--socket", "6009"]), Transport::Connect(6009));
		assert_eq!(transport(&["--socket=6009"]), Transport::Connect(6009));
	}

	#[test]
	fn port_waits_for_a_client() {
		assert_eq!(transport(&["--port", "6009"]), Transport::Listen(6009));
	}

	/// A client may add `--stdio` to the flags the user configured.
	#[test]
	fn a_socket_wins_over_stdio() {
		assert_eq!(
			transport(&["--stdio", "--socket=6009"]),
			Transport::Connect(6009)
		);
		assert_eq!(
			transport(&["--port=6009", "--stdio"]),
			Transport::Listen(6009)
		);
	}

	#[test]
	fn socket_and_port_exclude_each_other() {
		let error = Cli::try_parse_from(["nsis-lsp", "--socket=6009", "--port=6010"]).unwrap_err();

		assert_eq!(error.kind(), clap::error::ErrorKind::ArgumentConflict);
	}

	#[test]
	fn unknown_flags_are_rejected() {
		assert!(Cli::try_parse_from(["nsis-lsp", "--bogus=6009"]).is_err());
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
