@extends('layouts.site')

@section('head')
    <title>The Forge</title>
    <meta name="description" content="The magazine for people who build software.">
@endsection

@section('content')
    <section class="card" aria-labelledby="home-heading">
        <h1 id="home-heading">The Forge</h1>
        <p>The magazine for people who build software.</p>
        <p><a href="{{ route('login') }}">Log in to write for us</a></p>
        <p><a href="{{ route('halogen.admin.login') }}">Staff log in</a></p>
        <p><a href="{{ route('style-guide') }}">House style</a></p>
    </section>
@endsection
