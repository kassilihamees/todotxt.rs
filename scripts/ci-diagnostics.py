from collections import deque
import subprocess
import sys


def main():
    command = sys.argv[1:]
    if not command:
        raise SystemExit("usage: ci-diagnostics.py COMMAND [ARG ...]")

    recent_lines = deque(maxlen=30)
    with subprocess.Popen(
        command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
        text=True, encoding="utf-8", errors="replace",
    ) as process:
        for line in process.stdout:
            print(line, end="", flush=True)
            recent_lines.append(line)
        status = process.wait()

    if status:
        output = "".join(recent_lines).strip()[-3500:]
        escaped = output.replace("%", "%25").replace("\r", "%0D").replace("\n", "%0A")
        description = " ".join(command)
        print(f"::error::{description} exited with code {status}%0A{escaped}")
    return status


if __name__ == "__main__":
    sys.exit(main())
