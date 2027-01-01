{{-- A message's own Markdown would run here, and an HTML block keeps it as text. --}}
<x-mail::message>
<h1>{{ $title }}</h1>

<p>{{ $excerpt }}</p>

<x-mail::button :url="$url">
{{ $action }}
</x-mail::button>

<p>{{ $reason }}@if ($profileUrl) <a href="{{ $profileUrl }}">{{ $turnOff }}</a>@endif</p>

<x-slot:subcopy>
<x-mail::subcopy>
<p>{{ $hint }} <a href="{{ $url }}">{{ $url }}</a></p>
</x-mail::subcopy>
</x-slot:subcopy>
</x-mail::message>
