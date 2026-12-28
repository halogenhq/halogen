// Whether an input method holds the key, such as the Enter that picks a word or the Escape that drops it. Safari ends
// the composition before the key that ended it, and marks that key with 229 alone.
/** @internal */
export const isComposing = ({ isComposing, keyCode }: Pick<KeyboardEvent, 'isComposing' | 'keyCode'>) =>
    isComposing || keyCode === 229;
