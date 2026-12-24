@extends('layouts.site')

@section('head')
    <meta name="robots" content="noindex">
    <title>Log in · The Forge</title>
@endsection

@section('content')
    <section class="card" aria-labelledby="login-heading">
        <h1 id="login-heading">Log in to write for The Forge</h1>
        <form method="post" action="{{ route('login.store') }}" class="stack">
            @csrf
            <p class="stack">
                <label for="email">Email address</label>
                <input id="email" type="email" name="email" value="{{ old('email') }}" autocomplete="username" required autofocus @error('email') aria-invalid="true" aria-describedby="email-error" @enderror>
                @error('email')
                    <span id="email-error" role="alert">{{ $message }}</span>
                @enderror
            </p>
            <p class="stack">
                <label for="password">Password</label>
                <input id="password" type="password" name="password" autocomplete="current-password" required @error('password') aria-invalid="true" aria-describedby="password-error" @enderror>
                @error('password')
                    <span id="password-error" role="alert">{{ $message }}</span>
                @enderror
            </p>
            <p>
                <label class="check"><input type="checkbox" name="remember" value="1"> Remember me</label>
            </p>
            <button type="submit">Log in</button>
        </form>
    </section>
    <p class="muted">New to The Forge? <a href="{{ route('halogen.write.register') }}">Sign up to write for us</a>.</p>
    <p class="muted">Staff of the newsroom log in to <a href="{{ route('halogen.admin.login') }}">the admin panel</a>.</p>
@endsection
