<aside class="meetup-card">
    <p>Meetup</p>
    <h3>{{ $meetup->title }}</h3>
    @if ($meetup->cancelled_at !== null)
        <p>Called off</p>
    @else
        <p><time datetime="{{ $meetup->starts_at->toIso8601String() }}">{{ $startsAt->format('l j F Y, H:i') }}</time>@if ($meetup->venue !== null) · {{ $meetup->venue->name }}@endif</p>
    @endif
</aside>
