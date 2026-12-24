import type { Draw, Props } from './scenes';

export type Drawn = { type: string; props: Props; as?: [type: string, props?: Props]; children: (Drawn | string)[] };

// A scene as data, which `node.svelte` draws: a Svelte component is no value that another can hold.
export const drawSvelte: Draw<Drawn> = (type, given, ...children) => {
    const { as, key: _, onClick, ...props } = given ?? {};
    return { type, props: onClick ? { ...props, onclick: onClick } : props, as, children };
};
