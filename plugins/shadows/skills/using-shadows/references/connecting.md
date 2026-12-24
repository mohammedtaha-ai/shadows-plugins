# Connecting to Shadows

1. Shadows runs on the person's machine: `shadows serve`, by default at `http://127.0.0.1:4318`.
2. In Shadows: Settings, External agents, create a connection and choose its projects. The token is
   shown once.
3. Set it where the CLI starts: `SHADOWS_TOKEN=<token>`, and `SHADOWS_URL` when the address is not the
   default. Never write the token into a file that is committed, and never print it.
4. Restart the CLI and call `project_list`.

`401` means the token was revoked or never set. A refused connection means the daemon is not running.
