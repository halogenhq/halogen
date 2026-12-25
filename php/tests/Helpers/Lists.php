<?php

declare(strict_types=1);

use Halogen\Tests\Fixtures\Festival\Festival;
use Halogen\Tests\Fixtures\Models\Post;
use Illuminate\Support\Facades\DB;

use function Pest\Laravel\get;
use function Pest\Laravel\post;

/** What a page that shows already asks for again. */
function again(string $query, string $only): mixed
{
    $headers = ['X-Inertia' => 'true', 'X-Inertia-Version' => version('workshop'), 'X-Inertia-Partial-Component' => 'Halogen/Resources/Index', 'X-Inertia-Partial-Data' => $only];

    return get("/workshop/repairs?{$query}", $headers)->assertOk()->json();
}

/** @param array<string, mixed> $attributes */
function festival(array $attributes = []): Festival
{
    return Festival::query()->create(['title' => 'Midsummer', ...$attributes])->refresh();
}

function waiting(string $field, string $contents, string $name = 'ada.png', string $query = ''): string
{
    $token = post("/festival/uploads?resource=festivals&field={$field}{$query}", ['file' => sent($contents, $name)], ['Accept' => 'application/json'])->assertOk()->json('token');

    return is_string($token) ? $token : throw new UnexpectedValueException('The answer has no token.');
}

/** @return array<array-key, mixed> */
function edited(Festival $festival, string $part = 'record'): array
{
    return (array) json_decode((string) json_encode(data_get(propsOf(get("/festival/festivals/{$festival->id}/edit"), 'ResourcesEditProps'), $part)), associative: true);
}

/**
 * @param  array<string, mixed>  $attributes
 * @param  list<string>  $comments
 */
function dossier(array $attributes = [], array $comments = []): Post
{
    $post = article($attributes);
    foreach ($comments as $body) {
        DB::table('comments')->insert(['post_id' => $post->id, 'body' => $body]);
    }

    return $post;
}
