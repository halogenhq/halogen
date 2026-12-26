<?php

declare(strict_types=1);

use App\Enums\Role;
use App\Models\Post;
use App\Models\User;
use App\Models\Venue;
use Illuminate\Http\UploadedFile;
use Illuminate\Support\Facades\Storage;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\patch;
use function Pest\Laravel\post;

/** A photo as a browser sends it, whose type the server reads from its content. */
function photo(): UploadedFile
{
    return new UploadedFile(base_path('../../../examples/forge/media/venues/hanoi-1.jpg'), 'Main hall.jpg', 'image/jpeg', test: true);
}

it('shows no licensed cover to the freelancer who lists the post', function () {
    $covers = function (User $user): array {
        actingAs($user);

        /** @var list<array{id: int, cover: string|null}> $posts */
        $posts = data_get(get('/admin/forge/posts?per_page=100')->assertOk()->inertiaProps(), 'records.data');

        return array_filter(array_column($posts, 'cover', 'id'));
    };
    $covered = Post::query()->whereBelongsTo(persona(Role::Contributor))->whereNotNull('cover')->count();

    expect($covered)->toBeGreaterThan(0)->and($covers(persona(Role::Contributor)))->toBe([]);
});

it('adds a photo to a venue, and deletes it with the last venue that shows it', function () {
    actingAs(persona(Role::Admin));
    [$venue, $other] = Venue::query()->oldest('id')->take(2)->get()->all();
    $token = post("/admin/forge/uploads?resource=venues&field=photos&record={$venue->id}", ['file' => photo()], ['Accept' => 'application/json'])->assertOk()->json('token');
    $seeded = (array) $venue->getAttribute('photos');

    patch("/admin/forge/venues/{$venue->id}", formOf("/admin/forge/venues/{$venue->id}", ['photos' => [...$seeded, $token]]))->assertRedirect()->assertSessionHasNoErrors();

    $added = array_last((array) $venue->refresh()->getAttribute('photos'));
    assert(is_string($added));
    Storage::disk('public')->assertExists($added);
    $other->forceFill(['photos' => [$added]])->save();

    patch("/admin/forge/venues/{$venue->id}", formOf("/admin/forge/venues/{$venue->id}", ['photos' => $seeded]))->assertRedirect()->assertSessionHasNoErrors();
    Storage::disk('public')->assertExists($added);

    patch("/admin/forge/venues/{$other->id}", formOf("/admin/forge/venues/{$other->id}", ['photos' => []]))->assertRedirect()->assertSessionHasNoErrors();
    Storage::disk('public')->assertMissing($added)->assertExists('venues/hanoi-1.jpg');
});

it("shows a post's cover by a signed link, and none once its file is gone", function () {
    actingAs(persona(Role::Admin));
    $post = Post::query()->whereNotNull('cover')->firstOrFail();
    $cover = fn (): mixed => get("/admin/forge/posts/{$post->id}")->assertOk()->inertiaProps('record.cover');

    $url = $cover();
    assert(is_string($url));
    get($url)->assertOk();
    expect($url)->toContain('signature=');

    $post->forceFill(['cover' => 'covers/deleted.jpg'])->saveQuietly();
    expect($cover())->toBeNull();
});

it("shows a venue's photos and facts beside the meetups held there", function () {
    actingAs(persona(Role::Admin));
    $venue = Venue::query()->has('meetups')->oldest('id')->firstOrFail();

    $page = get("/admin/forge/venues/{$venue->id}")->assertOk();

    expect($page->inertiaProps('record.photos.0.viewer'))->toBe('image')
        ->and($page->inertiaProps('record.meetups_count'))->toBe($venue->meetups()->count())
        ->and($page->inertiaProps('relationManagers.0.name'))->toBe('meetups')
        ->and($page->inertiaProps())->toHaveKey('relationManager:meetups');
});

it("keeps a writer's abandoned drafts under 64 MB", function () {
    Storage::fake('local');
    actingAs(persona(Role::Editor));
    $send = fn () => post('/admin/forge/uploads?resource=posts&field=cover', ['file' => new UploadedFile(base_path('../../../examples/forge/media/covers/hanoi-meetup.jpg'), 'cover.jpg', test: true)], ['Accept' => 'application/json']);
    $send()->assertOk();
    $disk = Storage::disk('local');
    $disk->put($disk->allFiles('halogen-tmp')[0].'-draft', str_repeat('.', 64 * 1024 * 1024 - 1));

    $send()->assertUnprocessable()->assertJsonValidationErrors('file');
});
