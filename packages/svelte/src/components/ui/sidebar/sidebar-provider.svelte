<script lang="ts">
    import { untrack } from 'svelte';
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';
    import { useIsMobile } from '@/lib/use-mobile.svelte';
    import { setSidebar } from './context';

    const SIDEBAR_COOKIE_NAME = 'sidebar_state';
    const SIDEBAR_COOKIE_MAX_AGE = 60 * 60 * 24 * 7;
    const SIDEBAR_WIDTH = '16rem';
    const SIDEBAR_WIDTH_ICON = '3rem';
    const SIDEBAR_KEYBOARD_SHORTCUT = 'b';

    let {
        defaultOpen = true,
        open = $bindable(),
        onOpenChange,
        class: className,
        style,
        children,
        ...props
    }: SvelteHTMLElements['div'] & {
        defaultOpen?: boolean;
        open?: boolean;
        onOpenChange?: (open: boolean) => void;
    } = $props();

    const mobile = useIsMobile();
    let openMobile = $state(false);
    let internalOpen = $state(untrack(() => defaultOpen));
    const isOpen = $derived(open ?? internalOpen);

    function setOpen(value: boolean) {
        if (onOpenChange) {
            onOpenChange(value);
        } else if (open === undefined) {
            internalOpen = value;
        } else {
            open = value;
        }
        document.cookie = `${SIDEBAR_COOKIE_NAME}=${value}; path=/; max-age=${SIDEBAR_COOKIE_MAX_AGE}`;
    }

    function toggleSidebar() {
        if (mobile.current) {
            openMobile = !openMobile;
        } else {
            setOpen(!isOpen);
        }
    }

    function onkeydown(event: KeyboardEvent) {
        if (event.key === SIDEBAR_KEYBOARD_SHORTCUT && (event.metaKey || event.ctrlKey)) {
            event.preventDefault();
            toggleSidebar();
        }
    }

    setSidebar({
        get state() {
            return isOpen ? 'expanded' : 'collapsed';
        },
        get open() {
            return isOpen;
        },
        setOpen,
        get openMobile() {
            return openMobile;
        },
        setOpenMobile: (value) => (openMobile = value),
        get isMobile() {
            return mobile.current;
        },
        toggleSidebar,
    });
</script>

<svelte:window {onkeydown} />

<div
    data-slot="sidebar-wrapper"
    style="--sidebar-width: {SIDEBAR_WIDTH}; --sidebar-width-icon: {SIDEBAR_WIDTH_ICON};{style ?? ''}"
    class={cn('group/sidebar-wrapper flex min-h-svh w-full has-data-[variant=inset]:bg-sidebar', className)}
    {...props}
>
    {@render children?.()}
</div>
