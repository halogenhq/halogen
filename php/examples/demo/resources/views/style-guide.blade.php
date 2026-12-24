@extends('layouts.site')

@section('head')
    <title>House style · The Forge</title>
@endsection

@section('content')
    <section class="card" aria-labelledby="style-heading">
        <h1 id="style-heading">House style</h1>
        <div>
            <h2>Headlines</h2>
            <p>Say what happened, in sentence case and with no full stop. A question is a headline only when the article answers it.</p>
        </div>
        <div>
            <h2>Teasers</h2>
            <p>Two lines that stand alone in the newsletter, so never start one with the headline's words.</p>
        </div>
        <div>
            <h2>Names and versions</h2>
            <p>Write a project's name as its own site does: PostgreSQL, SQLite, htmx. Give the version at its first mention.</p>
        </div>
        <div>
            <h2>Code</h2>
            <p>Every sample compiles, and is short enough to read on a phone. Name the language of each block.</p>
        </div>
        <div>
            <h2>Links</h2>
            <p>Link the words that name the source, such as the release notes, and go to the original rather than to a report of it.</p>
        </div>
        <div>
            <h2>Covers</h2>
            <p>Use a picture that the magazine has a license for, and describe it for readers who can't see it.</p>
        </div>
    </section>
    <p class="muted">Ready to write? <a href="{{ route('login') }}">Log in to write for us</a>.</p>
@endsection
