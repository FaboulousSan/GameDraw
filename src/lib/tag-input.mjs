/** Same comma-separated input semantics as ajouterTagsPlusieursJeux. */
export function hasTagInput(value) {
  return value.split(',').some(tag => tag.trim().length > 0);
}
