<!DOCTYPE html>
<html lang="{{ app()->getLocale() }}">
    <head>
        <meta charset="utf-8" />
        <meta name="viewport" content="width=device-width, initial-scale=1" />
        <title>{{ __('Log in') }} - {{ config('app.name') }}</title>
        <style>
            :root { color-scheme: light dark; }
            body { font: 1rem/1.5 system-ui, sans-serif; margin: 10vh auto; max-width: 22rem; padding: 0 1rem; }
            label, input:not([type='checkbox']), button { box-sizing: border-box; display: block; font: inherit; width: 100%; }
            input:not([type='checkbox']) { margin: 0.25rem 0 1rem; padding: 0.5rem; }
            button { margin: 1rem 0; padding: 0.5rem; }
        </style>
    </head>
    <body>
        <h1>{{ config('app.name') }}</h1>
        <form method="post" action="{{ route('login.store') }}">
            @csrf
            <label for="email">{{ __('Email') }}</label>
            <input id="email" name="email" type="email" value="{{ old('email') }}" autocomplete="username" required autofocus @error('email') aria-invalid="true" aria-describedby="email-error" @enderror />
            @error('email')
                <p id="email-error" role="alert">{{ $message }}</p>
            @enderror
            <label for="password">{{ __('Password') }}</label>
            <input id="password" name="password" type="password" autocomplete="current-password" required />
            <label><input name="remember" type="checkbox" value="1" /> {{ __('Remember me') }}</label>
            <button>{{ __('Log in') }}</button>
        </form>
        <a href="{{ route('halogen.write.register') }}">{{ __('Write for us') }}</a>
    </body>
</html>
