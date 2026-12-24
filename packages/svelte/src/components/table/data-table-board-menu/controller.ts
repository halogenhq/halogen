import { createMenuController, type MenuController } from '@ui-sdk/svelte/menu';

export type CardTarget = { key: string; trigger: { readonly current: HTMLElement | null } };
export type CardMenuController = MenuController<CardTarget>;
export const createCardMenu = (): CardMenuController => createMenuController<CardTarget>();
