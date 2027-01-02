<!DOCTYPE html>
<html lang="{{ $locale }}" dir="{{ $direction }}" @class(['h-full', 'dark' => $appearance->isDark]) data-appearance="{{ $appearance->mode->value }}">
    <head>
        <meta charset="utf-8">
        <meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
        <meta name="robots" content="noindex, nofollow">
        <meta property="csp-nonce" nonce="{{ Vite::cspNonce() }}">
        @if ($imports !== null)
            <script type="importmap" data-cfasync="false" nonce="{{ Vite::cspNonce() }}">{!! $imports !!}</script>
        @endif
        <link rel="stylesheet" href="{{ $bundle->versionedUrl('fonts.css') }}">
        <link rel="stylesheet" href="{{ $stylesheet }}">
        @foreach ($presets as $url)
            <link rel="stylesheet" href="{{ $url }}">
        @endforeach
        @foreach ($stylesheets as $url)
            <link rel="stylesheet" href="{{ $url }}">
        @endforeach
        @if ($hasModulesToCome)
            {{-- The renderer links the stylesheets of a later page's modules here, so that the panel's own still win. --}}
            <meta name="halogen-module-stylesheets" content="">
        @endif
        @foreach ($ownStylesheets as $url)
            <link rel="stylesheet" href="{{ $url }}">
        @endforeach
        <link rel="icon" href="{{ $favicon }}">
        @if ($look->touchIcon !== null)
            <link rel="apple-touch-icon" href="{{ $look->touchIcon }}">
        @endif
        @if ($manifest !== null)
            <link rel="manifest" href="{{ $manifest }}">
        @endif
        @if ($look->themeColor !== null)
            <meta name="theme-color" content="{{ $appearance->isDark ? $look->themeColor->dark : $look->themeColor->light }}" data-light="{{ $look->themeColor->light }}" data-dark="{{ $look->themeColor->dark }}">
        @endif
        @foreach ($look->fonts as $font)
            @if ($font->url !== null)
                <link rel="stylesheet" href="{{ $font->url }}">
            @endif
        @endforeach
        @if ($css !== '')
            <style nonce="{{ Vite::cspNonce() }}">{!! $css !!}</style>
        @endif
        @includeWhen(! $isDrawn && $paint->kind !== null, 'halogen::first-paint-styles')
        @foreach ($preloads as $url)
            <link rel="modulepreload" href="{{ $url }}" nonce="{{ Vite::cspNonce() }}">
        @endforeach
        {{-- Cloudflare's Rocket Loader leaves a script with `data-cfasync="false"` before its `src` alone. --}}
        <script type="module" data-cfasync="false" src="{{ $bundle->versionedUrl('app.js') }}" nonce="{{ Vite::cspNonce() }}"></script>
        @foreach ($prefetches as $url)
            <link rel="prefetch" as="script" crossorigin href="{{ $url }}" nonce="{{ Vite::cspNonce() }}">
        @endforeach
        @if ($reloads)
            {{-- Vite's client, which reloads the page once a file that the plugin's `refresh` names changes. --}}
            @vite([])
        @endif
        @if ($isDrawn)
            @inertiaHead
        @endif
    </head>
    <body class="h-full antialiased">
        @if ($isDrawn)
            @inertia
        @else
            {{-- As `@inertia` prints it, which would ask the SSR server for a page that the browser draws. --}}
            <script data-page="app" type="application/json">{!! json_encode($page, JSON_HEX_TAG) !!}</script><div id="app"></div>
            @include('halogen::first-paint')
        @endif
    </body>
</html>
