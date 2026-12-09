"""Apply only to an independent pinned Xous checkout."""
import hashlib
import subprocess
import sys
from pathlib import Path

root = Path(sys.argv[1]).resolve()
rev = "ce9a96e16c18aaff69a3a17635c177c3e4026df6"
path = "apps-dabao/dabao-console/src/cmds.rs"
def git(*args):
    return subprocess.check_output(["git", "-C", str(root), *args])
if git("rev-parse", "HEAD").decode().strip() != rev:
    raise SystemExit("Wrong Xous revision")
original = git("show", "HEAD:" + path)
if hashlib.sha1(b"blob " + str(len(original)).encode() + b"\0" + original).hexdigest() != "24de39b6b3f3676f60723a3e2e58539f7e490eec":
    raise SystemExit("Unexpected upstream console blob")
anchor = "        let mut ret = String::new();"
source = original.decode()
if source.count(anchor) != 1:
    raise SystemExit("Unexpected console anchor")
patch = """        if let Some(line) = maybe_cmdline.as_ref() {
            let opcode = match line.trim() {
                "crypto info" => Some(0),
                "crypto bench software" => Some(1),
                "crypto bench cpu" => Some(2),
                "crypto bench sce" => Some(3),
                "crypto sce qualify pke" => Some(4),
                _ => None,
            };
            if let Some(opcode) = opcode {
                let cid = match self.common_env.xns.request_connection("_BaoBAB Crypto Bench_") {
                    Ok(cid) => cid,
                    Err(_) => return Ok(Some("ERR benchmark unavailable".into())),
                };
                let response = xous::send_message(cid, xous::Message::new_blocking_scalar(opcode, 0, 0, 0, 0));
                return Ok(Some(match response {
                    Ok(xous::Result::Scalar1(1)) => "Benchmark request complete; inspect logs".into(),
                    _ => "Benchmark failed or unavailable; inspect logs".into(),
                }));
            }
        }
"""
expected = source.replace(anchor, patch + anchor).encode()
target = root / path
if target.read_bytes() not in (original, expected):
    raise SystemExit("Unexpected console modifications")
dirty = git("status", "--porcelain", "--untracked-files=no").decode().splitlines()
allowed = {" M " + path}
if "--with-sce" in sys.argv[2:]:
    allowed.update({" M services/bao1x-hal-service/src/main.rs", " M services/bao1x-hal-service/Cargo.toml"})
if any(line not in allowed for line in dirty):
    raise SystemExit("Unexpected tracked modifications")
target.write_bytes(expected)
