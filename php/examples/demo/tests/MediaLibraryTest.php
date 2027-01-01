<?php

declare(strict_types=1);

use App\Admin\MediaResource;
use App\Enums\Role;
use App\Models\MediaFile;
use App\Models\Post;
use App\Models\Publication;
use App\Stores\MediaStore;
use Halogen\Events\RecordDeleted;
use Halogen\Stores\StaleSave;
use Halogen\Testing\StoreFixtures;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Storage;
use Illuminate\Validation\ValidationException;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;

// The disk keeps the seed's files from one test to the next, so each leaves the library as it was.
$seed = function (): void {
    $disk = Storage::disk('local');
    $disk->deleteDirectory('posts');
    foreach (['room' => 'hanoi-1.jpg', 'crowd' => 'hanoi-2.jpg'] as $name => $photo) {
        $disk->put("posts/hanoi-meetup-{$name}.jpg", (string) file_get_contents(base_path("../../../examples/forge/media/venues/{$photo}")));
    }
};
beforeEach($seed);
afterEach($seed);

/** The room's photo twice, which tie on their size, and files that are no images of the library. */
function fillTheFolder(): void
{
    $room = (string) Storage::disk('local')->get('posts/hanoi-meetup-room.jpg');
    foreach (['posts/hanoi-room-copy.jpg', 'posts/.hidden.jpg', 'posts/drafts/room.jpg'] as $path) {
        Storage::disk('local')->put($path, $room);
    }
    Storage::disk('local')->put('posts/notes.txt', 'Ask the venue for a second projector.');
}

/** An image with a new name, as the edit page's form hands it to the store. */
function renamed(string $from, string $to): MediaFile
{
    $image = (new MediaStore)->find($from) ?? throw new LogicException("The library has no [{$from}].");
    $image->name = $to;

    return $image;
}

function articleShowing(string $image): Post
{
    $post = new Post;
    $post->forceFill([
        'publication_id' => Publication::query()->where('slug', 'forge')->sole()->id, 'user_id' => persona(Role::Author)->id,
        'title' => uniqid('The meetup, in pictures '), 'content' => "<p>The room filled early.</p><img alt=\"The room\" data-id=\"posts/{$image}\">",
    ])->save();

    return $post->refresh();
}

it('keeps the contract of a record store', function () {
    fillTheFolder();
    actingAs(persona(Role::Editor));

    TestCase::assertStoreConforms(new MediaStore, new StoreFixtures(
        ['hanoi-meetup-room.jpg', 'hanoi-meetup-crowd.jpg', 'hanoi-room-copy.jpg'],
        search: [' ROOM ', ['hanoi-meetup-room.jpg', 'hanoi-room-copy.jpg']],
        sort: 'size',
        outside: '../covers/rust-release.jpg',
        update: ['hanoi-room-copy.jpg', fn (MediaFile $image): string => $image->name = 'hanoi-room-wide.jpg'],
    ));

    Storage::disk('local')->assertMissing(['posts/hanoi-room-copy.jpg', 'posts/hanoi-room-wide.jpg'])
        ->assertExists(['posts/hanoi-meetup-room.jpg', 'posts/notes.txt', 'covers/rust-release.jpg']);
});

it('renames an image under a free name that keeps its extension', function (string $name) {
    expect(fn () => (new MediaStore)->update('hanoi-meetup-room.jpg', renamed('hanoi-meetup-room.jpg', $name), null))->toThrow(ValidationException::class);

    Storage::disk('local')->assertExists(['posts/hanoi-meetup-room.jpg', 'posts/hanoi-meetup-crowd.jpg']);
})->with(['hanoi-meetup-crowd.jpg', 'hanoi-meetup-room.png', '../hanoi-meetup-room.jpg', '.hanoi-meetup-room.jpg', "hanoi\u{0}.jpg", 'a\\b.jpg']);

it('follows a rename into the articles that show the image', function () {
    // LIKE takes the _ for any character, and another image has this name.
    [$shown, $other] = [articleShowing('hanoi-meetup-room.jpg'), articleShowing('hanoi-meetup_room.jpg')];
    $renamed = (new MediaStore)->update('hanoi-meetup-room.jpg', renamed('hanoi-meetup-room.jpg', ' hanoi-meetup-hall.JPG '), null);

    expect($renamed->name)->toBe('hanoi-meetup-hall.JPG')
        ->and($shown->fresh()?->content)->toContain('data-id="posts/hanoi-meetup-hall.JPG"')
        ->and($shown->fresh()?->lock_version)->toBe($shown->lock_version + 1)
        ->and($other->fresh()?->getRawOriginal())->toEqual($other->getRawOriginal());
});

it('renames an image from its edit page', function () {
    /** @var TestCase $this */
    actingAs(persona(Role::Editor));
    $library = forge($this)->resource(MediaResource::class);
    $version = $library->edit('hanoi-meetup-room.jpg')->prop('record.$version');
    assert(is_string($version));
    get('/admin/forge/media/hanoi-meetup-room.jpg')->assertNotFound();
    get('/admin/forge/media/create')->assertNotFound();

    $library->update('hanoi-meetup-room.jpg', ['name' => 'hanoi-meetup-hall.jpg'], $version)->assertRedirect('/admin/forge/media/hanoi-meetup-hall.jpg/edit');
    Storage::disk('local')->assertMissing('posts/hanoi-meetup-room.jpg')->assertExists('posts/hanoi-meetup-hall.jpg');
    $library->update('hanoi-meetup-hall.jpg', ['name' => 'hanoi-meetup-crowd.jpg'])->assertInvalid('name');

    // An image has no page of its own, so its entry has no link.
    actingAs(persona(Role::Admin));
    $log = get('/admin/forge/activity?filter[resource][]=media')->assertOk()->inertiaProps();
    expect(data_get($log, 'records.data.*.record_key'))->toBe(['hanoi-meetup-hall.jpg', 'hanoi-meetup-blurred.jpg'])
        ->and(array_values((array) data_get($log, 'recordUrls')))->toBe([null, null]);
});

it('refuses a rename from a page that a replaced image overtook', function () {
    /** @var TestCase $this */
    actingAs(persona(Role::Editor));
    $library = forge($this)->resource(MediaResource::class);
    $opened = (new MediaStore)->version(renamed('hanoi-meetup-room.jpg', 'hanoi-meetup-hall.jpg'));
    $version = $library->edit('hanoi-meetup-room.jpg')->prop('record.$version');
    assert(is_string($version));
    Storage::disk('local')->put('posts/hanoi-meetup-room.jpg', 'a larger photo of the room');

    $library->update('hanoi-meetup-room.jpg', ['name' => 'hanoi-meetup-hall.jpg'], $version)->assertSessionHas('inertia.flash_data.conflict.theirs.name', 'hanoi-meetup-room.jpg');
    Storage::disk('local')->assertExists('posts/hanoi-meetup-room.jpg')->assertMissing('posts/hanoi-meetup-hall.jpg');
    expect(fn () => (new MediaStore)->update('hanoi-meetup-room.jpg', renamed('hanoi-meetup-room.jpg', 'hanoi-meetup-hall.jpg'), $opened))->toThrow(StaleSave::class);
});

it('deletes an image that no article shows, and logs that it is gone', function () {
    /** @var TestCase $this */
    Event::fake([RecordDeleted::class]);
    articleShowing('hanoi-meetup-crowd.jpg');
    actingAs(persona(Role::Editor));
    $library = forge($this)->resource(MediaResource::class);

    $library->callAction('delete', 'hanoi-meetup-crowd.jpg')->assertForbidden();
    $library->callAction('delete', 'hanoi-meetup-room.jpg')->assertRedirect();
    Storage::disk('local')->assertExists('posts/hanoi-meetup-crowd.jpg')->assertMissing('posts/hanoi-meetup-room.jpg');
    Event::assertDispatchedTimes(RecordDeleted::class, 1);

    actingAs(persona(Role::Admin));
    $log = get('/admin/forge/activity?filter[resource][]=media&filter[event][]=deleted')->assertOk()->inertiaProps();
    expect(data_get($log, 'records.data.*.record_key'))->toBe(['hanoi-meetup-room.jpg', 'hanoi-meetup-blurred.jpg'])
        ->and(array_values((array) data_get($log, 'recordUrls')))->toBe([null, null]);
});

it('orders the images of one size by their name across the pages, and weighs one page', function () {
    /** @var TestCase $this */
    actingAs(persona(Role::Editor));
    $library = forge($this)->resource(MediaResource::class);
    foreach (range(0, 26) as $slide) {
        Storage::disk('local')->put(sprintf('posts/slide-%02d.PNG', $slide), 'slide');
    }
    $names = fn (int $page): mixed => data_get(get("/admin/forge/media?sort=-size&search=%20SLIDE%20&per_page=25&page={$page}")->assertOk()->inertiaProps(), 'records.data.*.name');

    expect($names(1))->toBe(array_map(fn (int $at): string => sprintf('slide-%02d.PNG', $at), range(0, 24)))->and($names(2))->toBe(['slide-25.PNG', 'slide-26.PNG'])
        ->and($library->search('slide')->index()->prop('pageSummaries.size.sum'))->toEqual(125);
});

it('shows the library to the board and to no writer', function () {
    /** @var TestCase $this */
    actingAs(persona(Role::Viewer));
    $library = forge($this)->resource(MediaResource::class);
    $library->index()->assertCountTableRecords(2);
    $library->edit('hanoi-meetup-room.jpg')->assertForbidden();
    $library->update('hanoi-meetup-room.jpg', ['name' => 'hanoi-meetup-hall.jpg'])->assertRedirect();
    Storage::disk('local')->assertExists('posts/hanoi-meetup-room.jpg');

    foreach ([Role::Author, Role::Contributor, Role::Moderator] as $role) {
        actingAs(persona($role));
        get('/admin/forge/media')->assertForbidden();
    }
});
