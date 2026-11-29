"""Read one line, close the pipe, and preserve the client's exit status on every OS."""
import subprocess
import sys

producer = subprocess.Popen(sys.argv[1:], stdout=subprocess.PIPE)
producer.stdout.readline()
producer.stdout.close()
status = producer.wait(timeout=30)
print(f"{sys.argv[1]}={status}", file=sys.stderr)
raise SystemExit(status)
