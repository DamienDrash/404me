# Runs the README demo session against a throwaway database and records real output.
#   session.py <404me binary> <workdir> <cli.json> <mcp.json>
# The database lives in <workdir>/data and is encrypted with a random key from FOUR04ME_DB_KEY;
# nothing touches the OS keychain or the user's own data.
import json, os, re, secrets, shutil, subprocess, sys, pathlib

binary, work, cli_out, mcp_out = sys.argv[1:5]
work = pathlib.Path(work)
shutil.rmtree(work / "data", ignore_errors=True)
work.mkdir(parents=True, exist_ok=True)
shutil.copy(pathlib.Path(__file__).with_name("profile.json"), work / "erika.json")
env = dict(os.environ, FOUR04ME_HOME="data", FOUR04ME_DB_KEY=secrets.token_hex(32), FOUR04ME_LANG="en", COLUMNS="100")

res = []
def run(c):
    p = subprocess.run([binary, *c.split()], capture_output=True, text=True, cwd=work, env=env)
    o = (p.stdout + p.stderr).rstrip("\n")
    res.append({"cmd": "404me " + c, "out": o, "code": p.returncode})
    if p.returncode: sys.exit(f"{c}: {o}")
    return o

run("init")
run("profile import erika.json")
refs = re.findall(r"404ME-[A-Z0-9]{6}", run("request --broker acxiom-de --broker az-direct --broker regis24 --broker yourdata"))
run(f"draft {refs[0]}")
run(f"mark-sent {refs[0]} --channel draft")
run("status")
run("dashboard")
json.dump(res, open(cli_out, "w"), ensure_ascii=False, indent=1)

# MCP: the same database, a minimal JSON-RPC client over stdio
p = subprocess.Popen([binary, "mcp"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, cwd=work, env=env)
n = 0; log = []
def rpc(method, params=None, notify=False):
    global n
    m = {"jsonrpc": "2.0", "method": method}
    if params is not None: m["params"] = params
    if not notify: n += 1; m["id"] = n
    p.stdin.write(json.dumps(m) + "\n"); p.stdin.flush()
    return None if notify else json.loads(p.stdout.readline())
def call(name, a=None):
    r = rpc("tools/call", {"name": name, "arguments": a or {}})["result"]
    v = r.get("structuredContent") or r["content"][0]["text"]
    log.append({"tool": name, "args": a or {}, "error": r.get("isError", False), "result": v}); return v
init = rpc("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "demo", "version": "0"}})["result"]
rpc("notifications/initialized", notify=True)
tools = [t["name"] for t in rpc("tools/list")["result"]["tools"]]
call("get_dashboard"); call("list_cases", {"status": "draft"})
prof = call("list_profiles")["profiles"][0]["id"][:8]
call("create_requests", {"profile": prof, "brokers": ["deutsche-post-adress"]})
call("send", {"reference": "x"})  # must fail: there is no send tool
assert log[-1]["error"], "the MCP server must not offer a send tool"
json.dump({"server": init["serverInfo"], "tools": tools, "calls": log}, open(mcp_out, "w"), ensure_ascii=False, indent=1)
p.stdin.close(); p.wait()
print("session recorded")
