// Single in-flight action, no optimistic registry state, no writes on mount.
export function createWindowsStartupController({read,write,change}) {
  let alive=true, busy=false, state='unknown', error=false;
  const publish=()=>{if(alive)change({busy,state,error});};
  async function run(action) {
    if (!alive || busy) return;
    busy=true; error=false; publish();
    try {
      const next=await action();
      if (!['enabled','disabled','stale','unsupported'].includes(next)) throw Error('Invalid startup state');
      state=next;
    } catch { state='unknown'; error=true; }
    finally {busy=false;publish();}
  }
  return {refresh:()=>run(read), set(enabled){if(typeof enabled!=='boolean'||!['enabled','disabled','stale'].includes(state))return;return run(async()=>{const result=await write(enabled);if(result!==(enabled?'enabled':'disabled'))throw Error('Unexpected registration state');return result;});}, dispose(){alive=false;}};
}
