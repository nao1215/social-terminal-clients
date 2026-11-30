"""Compare the same event through both public CLI renderers, including null values."""
import json
import subprocess

NOTE = "99570b44a0c1be6d814417bb5c02abec44d32c4c25fac68a11a304a98ed53662"

def run(command, *flags):
    return subprocess.run(["nstr", command, NOTE, *flags], check=True, capture_output=True, text=True, encoding="utf-8").stdout

note = json.loads(run("note", "--json"))
thread = [json.loads(line) for line in run("thread", "--json").splitlines()]
parent = next(post for post in thread if post["id"] == NOTE)
same_name = note["user"]["name"] == parent["user"]["name"] == "Alice 🐈‍⬛"
note_text = run("note")
thread_text = run("thread")
same_text = note_text.splitlines()[0].startswith("Alice 🐈‍⬛ ") and note_text.strip() in thread_text
assert same_name and same_text, {"JSON names match and are nonnull": same_name, "text authors match": same_text, "note": note["user"], "thread": parent["user"]}
