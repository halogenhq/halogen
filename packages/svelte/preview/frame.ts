// `?scene=select` draws one scene, `&theme=dark` in the dark and `&dir=rtl` from the right.
const params = new URLSearchParams(location.search);

export const scene = params.get('scene');

document.documentElement.classList.toggle('dark', params.get('theme') === 'dark');
document.documentElement.dir = params.get('dir') ?? 'ltr';
