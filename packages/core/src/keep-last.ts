import { sameItems } from './json';

// The last result, for as long as the arguments stay the same.
export function keepLast<Args extends unknown[], Result>(compute: (...args: Args) => Result) {
    let last: { args: Args; result: Result } | undefined;
    return (...args: Args): Result => {
        if (!last || !sameItems(last.args, args)) last = { args, result: compute(...args) };
        return last.result;
    };
}
