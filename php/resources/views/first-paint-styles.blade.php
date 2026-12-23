{{-- The renderer draws into #app, which hides what stands beside it. The rules read the tokens of Halogen's core alone. --}}
<style nonce="{{ Vite::cspNonce() }}">
    #app:not(:empty) ~ [data-halogen-shell] { display: none; }
    [data-halogen-shell] { display: flex; min-height: 100svh; background: var(--background); color: var(--foreground); }
    [data-halogen-shell] .bar { border-radius: var(--radius); background: var(--inset); animation: halogen-shell-pulse 1.6s ease-in-out infinite; }
    [data-halogen-shell="app"] { background: var(--sidebar); }
    [data-halogen-shell="app"] .sidebar { display: var(--shell-docked, none); flex-direction: column; flex: none; box-sizing: border-box; width: var(--shell-width, var(--sidebar-width-open)); padding: 0.5rem; color: var(--sidebar-foreground); font-size: 0.875rem; }
    [data-halogen-shell="app"] .head { display: flex; flex-direction: column; gap: 0.5rem; padding: 0.5rem; }
    [data-halogen-shell="app"] :is(.brand, .tenant) { display: flex; align-items: center; height: 3rem; padding-inline: 0.5rem; overflow: hidden; white-space: nowrap; }
    [data-halogen-shell="app"] .brand { font-weight: 600; color: var(--foreground); }
    [data-halogen-shell="app"] .group { display: flex; flex-direction: column; gap: 0.25rem; padding: 0.5rem; }
    [data-halogen-shell="app"] .label { display: flex; align-items: center; height: 2rem; padding-inline: 0.5rem; font-size: 0.75rem; font-weight: 500; color: var(--sidebar-muted); }
    [data-halogen-shell="app"] .item { display: flex; align-items: center; gap: 0.5rem; height: var(--nav-item-h); padding-inline: 0.5rem; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
    [data-halogen-shell="app"] .icon { flex: none; width: 1rem; height: 1rem; }
    [data-halogen-shell="app"] .place { border-radius: 0.25rem; background: var(--sidebar-accent); }
    [data-halogen-shell="app"] .child { padding-inline-start: 2rem; }
    [data-halogen-shell="app"][data-collapsed] .sidebar { width: calc(var(--shell-width-collapsed, var(--sidebar-width-rail)) + 1rem); }
    [data-halogen-shell="app"][data-collapsed] :is(.brand, .tenant, .label, .item) { visibility: hidden; }
    [data-halogen-shell="app"] .main { flex: 1; min-width: 0; background: var(--background); }
    [data-halogen-shell="app"] .sidebar + .main { margin: var(--shell-inset, 0); margin-inline-start: 0; border-radius: var(--shell-radius, 0); box-shadow: 0 0 0 1px var(--border), var(--elevation-sm); }
    [data-halogen-shell="app"][data-collapsed] .sidebar + .main { margin-inline-start: var(--shell-inset, 0); }
    [data-halogen-shell="app"] .header { height: var(--topbar-height); border-bottom: 1px solid var(--border); }
    [data-halogen-shell="app"] .content { display: flex; flex-direction: column; gap: var(--region-gap); max-width: var(--content-width); margin-inline: auto; padding: var(--page-padding); }
    [data-halogen-shell="auth"] { align-items: flex-start; justify-content: center; padding: max(1.5rem, 16svh) 1.5rem 1.5rem; }
    [data-halogen-shell="auth"] .card { display: flex; flex-direction: column; gap: 1rem; width: 100%; max-width: 24rem; }
    [data-halogen-shell="auth"] h1 { margin: 0; text-align: center; font-size: 1.25rem; font-weight: 600; }
    [data-halogen-shell="auth"] .field { display: flex; flex-direction: column; gap: 0.5rem; font-size: 0.875rem; font-weight: 500; }
    [data-halogen-shell="auth"] input:not([type="checkbox"]) { height: var(--control-h); padding-inline: 0.75rem; border: 1px solid var(--input); border-radius: var(--radius); background: transparent; color: inherit; font: inherit; font-weight: 400; }
    [data-halogen-shell="auth"] input:focus-visible, [data-halogen-shell="auth"] button:focus-visible { outline: 2px solid var(--ring); outline-offset: 2px; }
    [data-halogen-shell="auth"] .check { display: flex; align-items: center; gap: 0.5rem; min-height: var(--control-h); font-size: 0.875rem; }
    [data-halogen-shell="auth"] .check input { position: relative; }
    [data-halogen-shell="auth"] .check input::after { content: ""; position: absolute; inset: min(0px, calc((100% - var(--hit)) / 2)); }
    [data-halogen-shell="auth"] .error { margin: 0; color: var(--danger-text); font-weight: 400; }
    [data-halogen-shell="auth"] button { height: var(--control-h); border: 0; border-radius: var(--radius); background: var(--primary); color: var(--primary-foreground); font: inherit; font-weight: 500; cursor: pointer; }
    @@media (min-width: 40rem) { [data-breakpoint="sm"] { --shell-docked: flex; --shell-inset: 0.5rem; --shell-radius: calc(var(--radius) * 1.4); } }
    @@media (min-width: 48rem) { [data-breakpoint="md"] { --shell-docked: flex; --shell-inset: 0.5rem; --shell-radius: calc(var(--radius) * 1.4); } }
    @@media (min-width: 64rem) { [data-breakpoint="lg"] { --shell-docked: flex; --shell-inset: 0.5rem; --shell-radius: calc(var(--radius) * 1.4); } }
    @@media (min-width: 80rem) { [data-breakpoint="xl"] { --shell-docked: flex; --shell-inset: 0.5rem; --shell-radius: calc(var(--radius) * 1.4); } }
    @@keyframes halogen-shell-pulse { 50% { opacity: 0.5; } }
    @@media (prefers-reduced-motion: reduce) { [data-halogen-shell] .bar { animation: none; } }
</style>
