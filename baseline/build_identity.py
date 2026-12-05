"""Stable experimental identity for exact overlay contents and RX/TX kind."""
import argparse
import hashlib
from pathlib import Path
from apply_presentation import PIN

def fingerprint(kind):
    if kind not in ("rx","tx"):raise ValueError("invalid build kind")
    h=hashlib.sha256()
    h.update(b"Z-Link experimental v1.0\0"+PIN.encode()+b"\0"+kind.encode()+b"\0")
    h.update(Path(__file__).with_name("apply_presentation.py").read_bytes())
    return h.hexdigest()

if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("kind",choices=["rx","tx"])
    a=p.parse_args()
    print(fingerprint(a.kind)[:7])
