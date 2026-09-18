"""WSL process helpers for the local-only repair command."""
import datetime, hashlib, os, signal, subprocess, uuid
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
SRC=ROOT/'.port/upstream'
PIN='d5f17d42d3683b207a495b6b54f209517aafe463'
PROFILE='qwen-swift'
ALIAS='qwen3.8-27b'
HOME=Path.home()
CACHE=HOME/'.local/share/viaduct-night'/hashlib.sha256(str(ROOT).encode()).hexdigest()[:12]
RUST='rust:1-bookworm'
QWEN=HOME/'bin/qwen'
PROF=HOME/'.config/llm'/('server.env.'+PROFILE)
def stamp(): return datetime.datetime.now().astimezone().isoformat(timespec='seconds')
def put(p,s):
    p.parent.mkdir(parents=True,exist_ok=True)
    tmp=p.with_name('.tmp-'+uuid.uuid4().hex)
    tmp.write_text(s,encoding='utf-8')
    tmp.replace(p)
def read(p): return p.read_text(encoding='utf-8',errors='replace')
def run(args,seconds,cwd=ROOT,env=None,name=None):
    with subprocess.Popen(args,cwd=cwd,env=env,stdin=subprocess.DEVNULL,stdout=subprocess.PIPE,
                          stderr=subprocess.STDOUT,start_new_session=True) as p:
        try:
            data=p.communicate(timeout=seconds)[0]
            return p.returncode,data.decode(errors='replace')
        except BaseException as exc:
            try: os.killpg(p.pid,signal.SIGKILL)
            except ProcessLookupError: pass
            if name: subprocess.run(['docker','rm','-f',name],capture_output=True,timeout=30)
            if isinstance(exc,subprocess.TimeoutExpired): return 124,'Timed out after '+str(seconds)+' seconds'
            raise
def require(args,seconds=60):
    code,s=run(args,seconds)
    if code: raise RuntimeError(s[-1500:])
    return s.strip()
def docker(image,cmd,mounts,timeout,online=False):
    name='vd-night-'+uuid.uuid4().hex
    args=['docker','run','--rm','--name',name,'--init','--cpus=4','--memory=6g',
          '--pids-limit=512','--security-opt=no-new-privileges','--cap-drop=ALL',
          '--user',str(os.getuid())+':'+str(os.getgid()),'-e','HOME=/tmp','-e','CARGO_HOME=/registry',
          '-e','CARGO_TARGET_DIR=/target','-e','CARGO_BUILD_JOBS=3','-e','CARGO_INCREMENTAL=0']
    if not online: args+=['--network','none']
    for host,target,mode in mounts: args+=['-v',str(host)+':'+target+':'+mode]
    return run(args+[image,'sh','-ec',cmd],timeout,name=name)
