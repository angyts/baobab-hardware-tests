"""Stage HAL sources for compile review; deliberately does not enable MMIO startup."""
import subprocess
import sys
from pathlib import Path

root = Path(sys.argv[1]).resolve()
here = Path(__file__).resolve().parent
rev = "ce9a96e16c18aaff69a3a17635c177c3e4026df6"
def git(*args):
    return subprocess.check_output(["git", "-C", str(root), *args], text=True)
if git("rev-parse", "HEAD").strip() != rev:
    raise SystemExit("Wrong Xous revision")
if git("status", "--porcelain").strip():
    raise SystemExit("Require independent clean Xous checkout")
src = root / "services/bao1x-hal-service/src"
main = src / "main.rs"
modules = {
    "sce_keccak": here.parent / "firmware/src/sce_keccak.rs",
    "sce_registers": here.parent / "firmware/src/sce_registers.rs",
    "timing": here.parent / "firmware/src/timing.rs",
    "owner_io": here / "owner_io.rs",
    "keccak_bench": here / "keccak_bench.rs",
    "service": here / "service.rs",
    "startup": here / "startup.rs",
    "pke_fixture": here / "pke_fixture.rs",
    "pke_driver": here / "pke_driver.rs",
}
# Opt-in compile/link review only; never activate vendor hardware.
vendor_review = "--vendor-link-review" in sys.argv[2:]
if vendor_review:
    if "--enable-experimental-sce" in sys.argv[2:]:
        raise SystemExit("Vendor link review cannot enable SCE startup")
    modules["vendor_bridge"] = here.parent / "vendor/compat/vendor_bridge.rs"
# Keep the software reference independent; use upstream RustCrypto Keccak.
manifest = src.parent / "Cargo.toml"
m = manifest.read_text()
if m.count("[dependencies]") != 1:
    raise SystemExit("Unexpected manifest")
for name in modules:
    if (src / (name + ".rs")).exists():
        raise SystemExit("Module collision: " + name)
for name, path in modules.items():
    (src / (name + ".rs")).write_text(path.read_text())
main.write_text("".join("mod " + name + ";\n" for name in modules) +
    "\nfn keccak256(input: &[u8]) -> [u8;32] {\n    use sha3::Digest;\n    sha3::Keccak256::digest(input).into()\n}\n" + main.read_text())
manifest.write_text(m.replace("[dependencies]", '[dependencies]\nsha3 = "=0.10.8"', 1))
if vendor_review:
    main.write_text(main.read_text() + """
// Link-review symbol only; never invoke the vendor operation.
#[link(name = "baobab_vendor", kind = "static")]
extern "C" {
    fn baobab_vendor_run(operation: extern "C" fn(), stage: *mut u32, status: *mut u32) -> i32;
}
#[used]
static VENDOR_LINK_REVIEW: unsafe extern "C" fn(extern "C" fn(), *mut u32, *mut u32) -> i32 = baobab_vendor_run;
""")
if "--enable-experimental-sce" in sys.argv[2:]:
    anchor = "    servers::rtc::start_rtc_service();"
    source = main.read_text()
    if source.count(anchor) != 1:
        raise SystemExit("Unexpected HAL startup anchor")
    main.write_text(source.replace(anchor, anchor + """
    // Experimental public fixtures only. Kernel page claims reject competing PIDs.
    match unsafe { startup::start_exclusive() } {
        Ok(()) => log::info!("Experimental SCE service startup requested"),
        Err(e) => log::error!("Experimental SCE unavailable: {:?}", e),
    }
"""))
    print("Experimental SCE startup enabled; physical qualification required.")
else:
    print("HAL sources staged for compilation only. Startup disabled.")
