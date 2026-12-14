/** Integer presentation for counts: a nonempty incomplete collection is never 100%. */
export function completionPercent(done, total) {
  return total > 0 ? Math.min(done === total ? 100 : 99, Math.round(done / total * 100)) : 0;
}
