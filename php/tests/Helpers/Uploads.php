<?php

declare(strict_types=1);

use Halogen\Tests\ArchiveTestCase;
use Halogen\Tests\Fixtures\Archive\Binder;
use Halogen\Tests\Fixtures\Archive\Paper;
use Halogen\Tests\Fixtures\Models\User;
use Illuminate\Http\File;
use Illuminate\Http\UploadedFile;
use Illuminate\Support\Facades\Session;
use Illuminate\Support\Facades\Storage;
use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\post;

function png(): string
{
    return (string) base64_decode('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==');
}

/** @return TestResponse<Response> */
function upload(UploadedFile $file, string $field = 'cover', string $panel = 'archive', string $query = '', string $resource = 'papers'): TestResponse
{
    return post("/{$panel}/uploads?resource={$resource}&field={$field}{$query}", ['file' => $file], ['Accept' => 'application/json']);
}

/**
 * A file for the form of the relation manager that lists the binder's papers.
 *
 * @return TestResponse<Response>
 */
function uploadToPapersOf(Binder $binder, string $query = '', string $field = 'cover', ?string $contents = null): TestResponse
{
    return upload(sent($contents ?? png()), $field, query: $query, resource: "binders/{$binder->id}/relations/papers");
}

/** A file as a browser sends it, whose name and type say what the sender wants. */
function sent(string $contents, string $name = 'cover.png', string $type = 'image/png'): UploadedFile
{
    $path = (string) tempnam(sys_get_temp_dir(), 'upload');
    file_put_contents($path, $contents);

    return new UploadedFile($path, $name, $type, test: true);
}

/** Another user in the same session, which keeps its token. */
function switchTo(User $user): void
{
    Session::forget('password_hash_web');
    actingAs($user);
}

function token(UploadedFile $file, string $field = 'cover', string $panel = 'archive'): string
{
    $token = upload($file, $field, $panel)->assertOk()->json('token');

    return is_string($token) ? $token : throw new UnexpectedValueException('The answer has no token.');
}

/** @param array{title?: string, cover?: string, poster?: string, scans?: list<string>, scan_names?: array<string, string>, secret?: bool} $attributes */
function paper(array $attributes = []): Paper
{
    if (isset($attributes['cover'])) {
        Storage::disk('local')->put($attributes['cover'], png());
    }
    if (isset($attributes['poster'])) {
        Storage::disk('public')->put($attributes['poster'], png());
    }
    foreach ($attributes['scans'] ?? [] as $path) {
        Storage::disk('local')->put($path, ArchiveTestCase::PDF);
    }

    return Paper::query()->create(['title' => 'The index', ...$attributes]);
}

/** The path that a save gives a file. */
function kept(string $directory, string $letter, string $extension): string
{
    return "{$directory}/".str_repeat($letter, 40).".{$extension}";
}

/** @param array<string, mixed> $attributes */
function binder(array $attributes = []): Binder
{
    return Binder::query()->create(['name' => 'Accounts', ...$attributes]);
}
