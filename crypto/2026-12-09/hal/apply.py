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
vendor_start = "--enable-vendor-sce" in sys.argv[2:]
if vendor_start and ("--vendor-link-review" in sys.argv[2:] or "--enable-experimental-sce" in sys.argv[2:]):
    raise SystemExit("Select exactly one SCE mode")
if vendor_start and "--acknowledge-unqualified-hardware" not in sys.argv[2:]:
    raise SystemExit("Vendor startup requires explicit experimental hardware acknowledgement")
vendor_review = "--vendor-link-review" in sys.argv[2:] or vendor_start
if vendor_review:
    if "--enable-experimental-sce" in sys.argv[2:]:
        raise SystemExit("Vendor link review cannot enable SCE startup")
    modules["vendor_bridge"] = here.parent / "vendor/compat/vendor_bridge.rs"
    modules["vendor_preflight"] = here.parent / "vendor/compat/preflight.rs"
    modules["vendor_ownership"] = here.parent / "vendor/compat/ownership.rs"
    modules["vendor_worker"] = here.parent / "vendor/compat/worker.rs"
    modules["vendor_unified"] = here.parent / "vendor/compat/unified.rs"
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
    fn baobab_qualify_three_g(stage: *mut u32, status: *mut u32) -> i32;
    fn ecc_PointMul(k: *const u8, point: *const u32, out: *mut u32, bits: u16);
    fn ecc_init(bits: u16, curve: u8) -> bool;
    fn curve_modular_mul(n: *const u32, x: *const u32, y: *const u32, out: *mut u32, bits: u16);
    fn baobab_vendor_run(operation: extern "C" fn(), stage: *mut u32, status: *mut u32) -> i32;
}
#[used]
static VENDOR_QUALIFY_REVIEW: unsafe extern "C" fn(*mut u32, *mut u32) -> i32 = baobab_qualify_three_g;
#[used]
static VENDOR_ECC_REVIEW: unsafe extern "C" fn(*const u8, *const u32, *mut u32, u16) = ecc_PointMul;
#[used]
static VENDOR_INIT_REVIEW: unsafe extern "C" fn(u16, u8) -> bool = ecc_init;
#[used]
static VENDOR_MUL_REVIEW: unsafe extern "C" fn(*const u32, *const u32, *const u32, *mut u32, u16) = curve_modular_mul;
#[used]
static VENDOR_LINK_REVIEW: unsafe extern "C" fn(extern "C" fn(), *mut u32, *mut u32) -> i32 = baobab_vendor_run;
""")
if vendor_start:
    anchor = "    servers::rtc::start_rtc_service();"
    source = main.read_text()
    if source.count(anchor) != 1:
        raise SystemExit("Unexpected HAL startup anchor")
    main.write_text(source.replace(anchor, anchor + """
    // Public fixtures only; no automatic cryptographic operation.
    match unsafe { vendor_unified::start_exclusive() } {
        Ok(()) => log::info!("Experimental vendor SCE startup requested"),
        Err(e) => log::error!("Experimental vendor SCE unavailable: {:?}", e),
    }
"""))
    print("Unqualified experimental vendor startup staged; not approved for flashing.")
elif "--enable-experimental-sce" in sys.argv[2:]:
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
