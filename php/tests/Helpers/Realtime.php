<?php

declare(strict_types=1);

use Halogen\Events\RecordsChanged;
use Halogen\Tests\Fixtures\Bureau\Dispatch;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Illuminate\Broadcasting\Channel;
use Illuminate\Support\Facades\Event;
use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\postJson;

const SOCKET = '1234.5678';

/** @return TestResponse<Response> */
function subscribe(string $channel, string $path = '/radio/forge', mixed $socket = SOCKET): TestResponse
{
    return postJson("{$path}/broadcasting/auth", ['channel_name' => $channel, 'socket_id' => $socket]);
}

/** @return list<RecordsChanged> */
function changes(): array
{
    /** @var list<RecordsChanged> */
    return Event::dispatched(RecordsChanged::class)->flatten()->all();
}

/** @return list<string> */
function heardOn(RecordsChanged $event): array
{
    return array_map(fn (Channel $channel): string => $channel->name, $event->broadcastOn());
}

/** @return array{Publication, Editor} */
function bureau(string $role = 'editor', string $name = 'Ada Lovelace', string $slug = 'forge'): array
{
    $publication = Publication::query()->where('slug', $slug)->first() ?? publication($slug);
    $editor = editor($publication);
    $editor->forceFill(['role' => $role, 'name' => $name])->save();
    switchTo($editor);

    return [$publication, $editor];
}

/** @param array<string, mixed> $attributes */
function dispatched(Publication $publication, array $attributes = []): Dispatch
{
    return Dispatch::query()->create(['publication_id' => $publication->id, 'headline' => 'Night train', ...$attributes])->refresh();
}
