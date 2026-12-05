"""Private local experimental build, Linux/WSL2; never connects to the radio.

Creates a fresh pinned checkout, applies the UI overlay, runs regression
tests and original packer, validates bytes and keeps notices with outputs.
No flash commands, no release/signature/upload. Failure leaves no output
bundle. Use only for noncommercial experimentation.
"""
import argparse
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path
sys.dont_write_bytecode = True
from apply_presentation import PIN
from build_identity import fingerprint
from check_experimental_ffw import check

HERE=Path(__file__).resolve().parent
UPSTREAM="https://github.com/FerriteFW/ferrite.git"
NOTICES=("LICENSE.md","THIRD-PARTY-LICENSES.md","TRADEMARKS.md")

def run(args,cwd,env=None):
    subprocess.run(args,cwd=cwd,env=env,check=True)

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--output",required=True,type=Path,help="new private directory outside the source checkout")
    p.add_argument("--kind",choices=["rx","tx","both"],default="rx")
    a=p.parse_args()
    out=a.output.expanduser().resolve()
    root=HERE.parent
    if sys.platform!="linux":raise SystemExit("Use Linux or WSL2 with the upstream prerequisites installed")
    if out.exists() or out.is_relative_to(root):raise SystemExit("Output must be a new private directory outside the repo")
    if not out.parent.is_dir():raise SystemExit("Output parent does not exist")
    if subprocess.check_output(["git","-C",str(root),"status","--porcelain"],text=True).strip():
        raise SystemExit("Use a clean committed Z-Link checkout")
    revision=subprocess.check_output(["git","-C",str(root),"rev-parse","HEAD"],text=True).strip()
    for exe in ("git","rustup","cargo","python3","arm-none-eabi-size","arm-none-eabi-objdump","arm-none-eabi-nm","shasum"):
        if shutil.which(exe) is None:raise SystemExit("Missing prerequisite: "+exe)
    env=os.environ.copy()
    env["FERRITE_OFFICIAL"]=""
    env.pop("FERRITE_COMMIT",None)
    kinds=("rx","tx") if a.kind=="both" else (a.kind,)
    # Stage in a sibling temporary directory, then atomically rename
    # only after every requested test/build/check succeeds.
    with tempfile.TemporaryDirectory(prefix="zlink-local-",dir=out.parent) as tmp:
        work=Path(tmp)
        upstream=work/"upstream"
        run(["git","init",str(upstream)],work)
        run(["git","remote","add","origin",UPSTREAM],upstream)
        run(["git","fetch","--depth=1","origin",PIN],upstream)
        run(["git","checkout","--detach","FETCH_HEAD"],upstream)
        run([sys.executable,str(HERE/"apply_presentation.py"),str(upstream)],work)
        run(["git","diff","--check"],upstream)
        run(["rustup","toolchain","install"],upstream,env)
        for crate in ("ferrite-ui","ferrite-app","ferrite-core","ferrite-radio","ferrite-store"):
            run(["cargo","test","--locked","-p",crate],upstream,env)
        run([sys.executable,"-m","unittest","tools/test_ffw.py"],upstream,env)
        stage=work/"verified"
        stage.mkdir(mode=0o700)
        for n in NOTICES:shutil.copy2(upstream/n,stage/n)
        (stage/"NOTICE.txt").write_text("Z-Link OS v1.0 Experimental\nDerived from Ferrite 0.9.10.\nCopyright 2026 Alex Harvey (https://ferritefw.dev).\nPolyForm Noncommercial 1.0.0.\nUnofficial; not supported by FerriteFW.\nNot approved for installation.\n",encoding="utf-8")
        for kind in kinds:
            full=fingerprint(kind)
            build=full[:7]
            variant=dict(env,FERRITE_COMMIT=build)
            run(["sh","tools/mkbtf.sh"]+(["tx"] if kind=="tx" else []),upstream,variant)
            name="ferrite-tx" if kind=="tx" else "ferrite"
            package=upstream/"target"/(name+".ffw")
            binary=upstream/"target"/(name+".bin")
            report=check(upstream,package,kind,build,binary)
            report.update(zlink_revision=revision,upstream_revision=PIN,overlay_fingerprint=full)
            dest=stage/f"ZLink-v1.0-experimental-{kind}-{build}.ffw"
            shutil.copy2(package,dest)
            if hashlib.sha256(dest.read_bytes()).hexdigest()!=report["package_sha256"]:
                raise RuntimeError("copy changed package")
            (stage/f"{kind}-review.json").write_text(json.dumps(report,indent=2)+"\n",encoding="utf-8")
        if out.exists():raise RuntimeError("output appeared during build")
        stage.rename(out)
    print("Private offline build bundle:",out)
    print("No radio access. Not installation approval.")

if __name__=="__main__":main()
