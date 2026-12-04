#!/usr/bin/env python3
from pathlib import Path
import subprocess,json,hashlib,re,argparse
from guest_results import validate_guest_results
parser=argparse.ArgumentParser();parser.add_argument("--iommu",action="store_true");options=parser.parse_args()
R=Path(__file__).resolve().parents[2];O=R/'target/vm';import pwd,os
try: pwd.getpwnam('geodd'); runner=['sudo','-n','-u','geodd','-g','kvm']
except KeyError: runner=[]  # this user can open /dev/kvm directly
args=runner+['qemu-system-x86_64','-machine','q35,accel=kvm','-cpu','host','-m','512','-smp','2','-nodefaults','-display','none','-serial','stdio','-monitor','none','-no-reboot','-nic','none','-device','edu,addr=01.0,dma_mask=4294967295','-kernel',str(O/'vmlinuz'),'-initrd',str(O/'initramfs.cpio.gz'),'-append','console=ttyS0 rdinit=/init panic=-1 nokaslr kho=off']
if options.iommu:
 args[args.index('-append')+1]+=' intel_iommu=on iommu.strict=1'
 args+=['-device','intel-iommu,intremap=off,caching-mode=on']
suffix='-iommu' if options.iommu else ''
# Replace any earlier result first: every exit below leaves a failed record unless this
# run itself passes.
(R/('reports/vm-adapter'+suffix+'-validation.json')).write_text(json.dumps({'passed':False,'validation_errors':['run did not complete'],'exit_code':None,'timeout':False,'guest_results':[]},indent=2)+'\n')
if not runner and os.geteuid()==0:
 raise SystemExit('refusing to run the guest as root; run as a user with /dev/kvm access')
missing=[str(f) for f in (O/'vmlinuz',O/'initramfs.cpio.gz') if not f.is_file()]
if missing:
 # Never leave an older PASS standing when this run cannot start.
 d={'passed':False,'validation_errors':['missing inputs: '+', '.join(missing)],'exit_code':None,'timeout':False,'guest_results':[]}
 (R/('reports/vm-adapter'+suffix+'-validation.json')).write_text(json.dumps(d,indent=2)+'\n');print(json.dumps(d,indent=2));raise SystemExit(1)
timeout=False
try:
 p=subprocess.run(args,capture_output=True,text=True,timeout=90);out=p.stdout+p.stderr;code=p.returncode
except subprocess.TimeoutExpired as e:
 timeout=True;out=(e.stdout or b'').decode(errors='replace')+(e.stderr or b'').decode(errors='replace');code=None
(R/('reports/vm-adapter'+suffix+'-serial.log')).write_text(out)
results=[json.loads(m) for m in re.findall(r'NV_RS_VM_PASS (\{[^\n]*\})',out)]
validation_errors=validate_guest_results(results,out,options.iommu)
d={'passed':not timeout and code==0 and not validation_errors,'validation_errors':validation_errors,'exit_code':code,'timeout':timeout,'guest_results':results,'command':args,'scope':'Real Linux PCI/MMIO/coherent-DMA/IRQ adapters and Rust-backed unpublished GV100-format page tables and coherent instance blocks in QEMU EDU, not NVIDIA hardware or CUDA parity. Production adapter sources use guest-only EDU admission macro.','inputs':{str(p.relative_to(R)):hashlib.sha256(p.read_bytes()).hexdigest() for p in [O/'vmlinuz',O/'initramfs.cpio.gz',R/'target/vm-module/nv_rs_edu_test.ko']},'specification':'https://www.qemu.org/docs/master/specs/edu.html'}
(R/('reports/vm-adapter'+suffix+'-validation.json')).write_text(json.dumps(d,indent=2)+'\n');print(json.dumps(d,indent=2));raise SystemExit(0 if d['passed'] else 1)
