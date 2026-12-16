#!/usr/bin/env python3
import csv, json, subprocess, pathlib
root = pathlib.Path(__file__).resolve().parents[1]
data = json.loads(subprocess.check_output(['cargo','metadata','--locked','--format-version','1'], cwd=root))
with (root/'license-metadata.csv').open('w', newline='') as f:
    w=csv.writer(f)
    w.writerow(['name','version','source','license','license_file','review'])
    for p in sorted(data['packages'], key=lambda p:(p['name'],p['version'])):
        w.writerow([p['name'],p['version'],p.get('source'),p.get('license'),p.get('license_file'),'MANUAL_REVIEW' if p.get('license') or p.get('license_file') else 'MISSING_LICENSE_METADATA'])
print('Metadata exported; manual license and notice review required. Not release clearance.')
