import { cva } from 'class-variance-authority';

export const navigationMenuTriggerStyle = cva(
    'group/navigation-menu-trigger inline-flex h-9 w-max items-center justify-center rounded-lg px-2.5 py-1.5 text-sm font-medium transition-all outline-none hover:bg-muted focus:bg-muted focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-1 disabled:pointer-events-none disabled:opacity-50 data-popup-open:bg-muted/50 data-popup-open:hover:bg-muted data-open:bg-muted/50 data-open:hover:bg-muted data-open:focus:bg-muted',
);

export { default as NavigationMenu } from './navigation-menu.vue';
export { default as NavigationMenuContent } from './navigation-menu-content.vue';
export { default as NavigationMenuItem } from './navigation-menu-item.vue';
export { default as NavigationMenuLink } from './navigation-menu-link.vue';
export { default as NavigationMenuList } from './navigation-menu-list.vue';
export { default as NavigationMenuTrigger } from './navigation-menu-trigger.vue';
export { default as NavigationMenuIndicator } from './navigation-menu-indicator.vue';
export { default as NavigationMenuPositioner } from './navigation-menu-positioner.vue';
