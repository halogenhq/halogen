{{-- The renderer draws into #app, which hides what stands beside it. The rules read the tokens of Halogen's core alone, and a theme's background wins over theirs. --}}
<style nonce="{{ Vite::cspNonce() }}">
    #app:not(:empty) ~ [data-halogen-shell] { display: none; }
    :where([data-halogen-shell]) { background: var(--background); }
    [data-halogen-shell] { display: flex; min-height: 100svh; color: var(--foreground); }
    [data-halogen-shell] .bar { border-radius: var(--radius); background: var(--muted); animation: halogen-shell-pulse 1.6s ease-in-out infinite; }
    [data-halogen-shell="app"]:has(.sidebar) { background: var(--sidebar); }
    [data-halogen-shell="app"] .sidebar { display: var(--shell-docked, none); flex-direction: column; flex: none; box-sizing: border-box; width: var(--shell-width, 16rem); padding: 0.5rem; color: var(--sidebar-foreground); font-size: 0.875rem; }
    [data-halogen-shell="app"] .head { display: flex; flex-direction: column; gap: 0.5rem; padding: 0.5rem; }
    [data-halogen-shell="app"] :is(.brand, .tenant) { display: flex; align-items: center; height: 3rem; padding-inline: 0.5rem; overflow: hidden; white-space: nowrap; }
    [data-halogen-shell="app"] .brand { font-weight: 500; }
    [data-halogen-shell="app"] .group { display: flex; flex-direction: column; padding: 0.5rem; }
    [data-halogen-shell="app"] .label { display: flex; align-items: center; height: 2rem; padding-inline: 0.5rem; font-size: 0.75rem; font-weight: 500; opacity: 0.7; }
    [data-halogen-shell="app"] .item { display: flex; align-items: center; gap: 0.5rem; height: 2rem; padding-inline: 0.5rem; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
    [data-halogen-shell="app"] .icon { flex: none; width: 1rem; height: 1rem; }
    [data-halogen-shell="app"] .place { border-radius: 0.25rem; background: var(--sidebar-accent); }
    [data-halogen-shell="app"] .child { padding-inline-start: 2rem; }
    [data-halogen-shell="app"][data-collapsed] .sidebar { width: calc(var(--shell-width-collapsed, 3rem) + 1rem); }
    [data-halogen-shell="app"][data-collapsed] :is(.brand, .tenant, .label, .item) { visibility: hidden; }
    @@media (width < 80rem) { [data-halogen-shell="app"][data-collapses] .sidebar { width: calc(var(--shell-width-collapsed, 3rem) + 1rem); } [data-halogen-shell="app"][data-collapses] :is(.brand, .tenant, .label, .item) { visibility: hidden; } }
    [data-halogen-shell="app"] .main { container-type: inline-size; flex: 1; min-width: 0; background: var(--background); }
    [data-halogen-shell="app"] .sidebar + .main { margin-block: var(--shell-inset, 0px); margin-inline-end: var(--shell-inset, 0px); border-radius: var(--shell-radius, 0px); box-shadow: 0 1px 3px 0 rgb(0 0 0 / 0.1), 0 1px 2px -1px rgb(0 0 0 / 0.1); }
    [data-halogen-shell="app"] .header { height: var(--header-height); border-bottom: 1px solid var(--border); }
    [data-halogen-shell="app"] .content { display: flex; flex-direction: column; gap: 0.75rem; max-width: 80rem; margin-inline: auto; padding: 1rem 0.75rem; }
    [data-halogen-shell="app"] .title { font-size: 1.75rem; line-height: 2.125rem; font-weight: 600; letter-spacing: -0.025em; overflow-wrap: anywhere; }
    [data-halogen-shell="app"] .bar.title { width: 12rem; height: 2.125rem; }
    [data-halogen-shell="app"] .beside-form { display: none; }
    [data-halogen-shell="auth"] { align-items: flex-start; justify-content: center; padding: 7.5rem 1.25rem 1.5rem; }
    [data-halogen-shell="auth"] .card { display: flex; flex-direction: column; gap: 1.25rem; box-sizing: border-box; width: 100%; max-width: 24rem; }
    [data-halogen-shell="auth"] h1 { margin: 0 0 0.25rem; font-size: 1.5rem; line-height: 2rem; font-weight: 600; letter-spacing: -0.025em; }
    [data-halogen-shell="auth"] .field { display: flex; flex-direction: column; gap: 0.5rem; margin-bottom: 0.25rem; font-size: 0.875rem; line-height: 1.25rem; font-weight: 500; }
    [data-halogen-shell="auth"] input:not([type="checkbox"]) { box-sizing: border-box; height: 2.5rem; padding-inline: 0.625rem; border: 1px solid var(--input); border-radius: var(--radius); background: transparent; color: inherit; font: inherit; font-weight: 400; }
    [data-halogen-shell="auth"] input:focus-visible, [data-halogen-shell="auth"] button:focus-visible { outline: 2px solid var(--ring); outline-offset: 2px; }
    [data-halogen-shell="auth"] .check { display: flex; align-items: center; gap: 0.5rem; font-size: 0.875rem; line-height: 1.25rem; }
    [data-halogen-shell="auth"] .check input { position: relative; }
    [data-halogen-shell="auth"] .check input::after { content: ""; position: absolute; inset: min(0px, calc((100% - 1.5rem) / 2)); }
    [data-halogen-shell="auth"] .notice { margin: 0; padding: 0.5625rem 0.625rem; padding-inline-start: 2.125rem; border: 1px solid var(--border); border-radius: var(--radius); font-size: 0.875rem; line-height: 1.25rem; }
    [data-halogen-shell="auth"] .error { margin: 0; color: var(--destructive); font-weight: 400; }
    [data-halogen-shell="auth"] button { height: 2.5rem; border: 0; border-radius: var(--radius); background: var(--primary); color: var(--primary-foreground); font: inherit; font-weight: 500; cursor: pointer; }
    @@media (min-width: 40rem) { [data-breakpoint="sm"] { --shell-docked: flex; --shell-inset: 0.5rem; --shell-radius: calc(var(--radius) * 1.4); } }
    @@media (min-width: 40rem) { [data-halogen-shell="app"] .content { gap: 1.5rem; padding: 1.5rem; } [data-halogen-shell="app"] .title { font-size: 1.875rem; line-height: 2.25rem; } [data-halogen-shell="app"] .bar.title { height: 2.25rem; } }
    @@container (width > 51rem) { [data-halogen-shell="app"] .of-form { display: none; } [data-halogen-shell="app"] .beside-form { display: block; } }
    @@media (min-width: 40rem) { :where([data-halogen-shell="auth"]) { background: var(--sidebar); } [data-halogen-shell="auth"] { padding: calc(13svh + 3.5rem) 1.5rem 1.5rem; } [data-halogen-shell="auth"] .card { padding: 1.5rem; border-radius: calc(var(--radius) * 1.4); background: var(--card); box-shadow: 0 0 0 1px color-mix(in oklab, var(--foreground) 10%, transparent); } }
    @@media (pointer: coarse) { [data-halogen-shell="auth"] :is(input:not([type="checkbox"]), button) { height: 2.75rem; } }
    @@media (min-width: 48rem) { [data-breakpoint="md"] { --shell-docked: flex; --shell-inset: 0.5rem; --shell-radius: calc(var(--radius) * 1.4); } }
    @@media (min-width: 64rem) { [data-breakpoint="lg"] { --shell-docked: flex; --shell-inset: 0.5rem; --shell-radius: calc(var(--radius) * 1.4); } }
    @@media (min-width: 80rem) { [data-breakpoint="xl"] { --shell-docked: flex; --shell-inset: 0.5rem; --shell-radius: calc(var(--radius) * 1.4); } }
    @@keyframes halogen-shell-pulse { 50% { opacity: 0.5; } }
    @@media (prefers-reduced-motion: reduce) { [data-halogen-shell] .bar { animation: none; } }
</style>
