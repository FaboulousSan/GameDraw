import { describe, expect, it } from "vitest";
import { motionDuration, motionScrollBehavior } from "./ui-motion";
import { THEMES, accentForeground } from "./themes";

function luminance(hex: string): number {
  const rgb = [1,3,5].map(i => parseInt(hex.slice(i,i+2),16)/255).map(x => x <= .04045 ? x/12.92 : ((x+.055)/1.055)**2.4);
  return .2126*rgb[0]+.7152*rgb[1]+.0722*rgb[2];
}

describe("C9 motion and accessible accents", () => {
  it("caps UI motion and rejects invalid durations", () => {
    expect([motionDuration(200,false),motionDuration(999,false),motionDuration(-3,false),motionDuration(NaN,false)]).toEqual([200,300,0,0]);
  });
  it("disables motion when requested", () => { expect(motionDuration(200,true)).toBe(0); });
  it("supports node without window", () => { expect(motionScrollBehavior()).toBe("smooth"); });
  it.each(Object.entries(THEMES))("theme %s: contrast >= 4.5:1", (_name,t) => {
    const a=luminance(t.accent), b=luminance(accentForeground(t.accent));
    expect((Math.max(a,b)+.05)/(Math.min(a,b)+.05)).toBeGreaterThanOrEqual(4.5);
  });
});
