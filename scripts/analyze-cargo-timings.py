#!/usr/bin/env python3
"""Summarize Cargo --timings HTML reports: slowest units and an approximate critical path."""
import argparse,json,re,sys
from pathlib import Path

def load_units(path):
    text=Path(path).read_text()
    m=re.search(r'const\s+UNIT_DATA\s*=\s*',text)
    if not m: raise SystemExit(f'{path}: UNIT_DATA not found')
    dec=json.JSONDecoder()
    units,end=dec.raw_decode(text[m.end():].lstrip())
    if not isinstance(units,list): raise SystemExit(f'{path}: UNIT_DATA is not a list')
    return units

def label(u):
    return (u.get('name','?')+' '+u.get('target','')).strip()

def main():
    ap=argparse.ArgumentParser()
    ap.add_argument('report',nargs='?',default='target/dev/cargo-timings/cargo-timing.html')
    ap.add_argument('--top',type=int,default=25)
    args=ap.parse_args()
    units=load_units(args.report)
    if not units:
        print('no dirty units in report; run the build after touching sources or use a clean target dir')
        return 0
    for u in units: u['end']=u.get('start',0)+u.get('duration',0)
    wall=max(u['end'] for u in units)
    print(f'units: {len(units)}; reported wall span: {wall:.2f}s')
    print('\n## slowest units')
    for u in sorted(units,key=lambda x:x.get('duration',0),reverse=True)[:args.top]:
        meta=u.get('rmeta_time')
        extra=f' rmeta={meta:.2f}s' if isinstance(meta,(int,float)) else ''
        print(f"{u.get('duration',0):8.2f}s  start={u.get('start',0):8.2f}s  {label(u)}{extra}")

    # Reverse the unblocked edges. Cargo records which units each unit unblocks;
    # walking to the latest-finishing blocker approximates the dependency critical path.
    preds={}
    for u in units:
        for v in u.get('unblocked_units',u.get('unlocked_units',[])):
            preds.setdefault(v,[]).append(u.get('i'))
    cur=max(units,key=lambda x:x['end']).get('i')
    path=[]
    seen=set()
    byi={u.get('i'):u for u in units}
    while cur in byi and cur not in seen:
        seen.add(cur); u=byi[cur]; path.append(u)
        ps=[byi[p] for p in preds.get(cur,[]) if p in byi]
        if not ps: break
        cur=max(ps,key=lambda x:x['end']).get('i')
    path.reverse()
    print('\n## approximate dependency critical path')
    for u in path:
        print(f"{u.get('duration',0):8.2f}s  end={u['end']:8.2f}s  {label(u)}")
    print(f'\ncritical-path compile duration sum: {sum(u.get("duration",0) for u in path):.2f}s')
    return 0
if __name__=='__main__': sys.exit(main())
