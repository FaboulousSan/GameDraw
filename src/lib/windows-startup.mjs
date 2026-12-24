// Single in-flight action, no optimistic registry state, no writes on mount.
// A focus/refresh during an operation requests a trailing read, never a write.
export function createWindowsStartupController({read,write,change}) {
  let alive=true, busy=false, state='unknown', error=false, refreshPending=false;
  const publish=()=>{if(alive)change({busy,state,error});};
  const validate=next=>{
    if (!['enabled','enabled-tray','disabled','stale','unsupported'].includes(next)) throw Error('Invalid startup state');
    return next;
  };
  async function run(action) {
    if (!alive || busy) return;
    busy=true; error=false; publish();
    try {
      let next=validate(await action());
      // Do not publish a snapshot already invalidated by a new focus event.
      // Multiple requests during one I/O operation collapse to one trailing read.
      while (alive && refreshPending) {
        refreshPending=false;
        next=validate(await read());
      }
      if (alive) state=next;
    } catch { state='unknown'; error=true; }
    finally {refreshPending=false;busy=false;publish();}
  }
  return {
    refresh(){if (!alive) return Promise.resolve();if(busy){refreshPending=true;return Promise.resolve();}return run(read);},
    set(enabled,minimized=false){if(typeof enabled!=='boolean'||typeof minimized!=='boolean'||(!enabled&&minimized)||!['enabled','enabled-tray','disabled','stale'].includes(state))return;return run(async()=>{const result=await write(enabled,minimized);if(result!==(enabled?(minimized?'enabled-tray':'enabled'):'disabled'))throw Error('Unexpected registration state');return result;});},
    dispose(){alive=false;refreshPending=false;}
  };
}
