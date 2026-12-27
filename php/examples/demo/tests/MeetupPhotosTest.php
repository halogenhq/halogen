<?php

declare(strict_types=1);

use App\Enums\Role;
use App\Models\Meetup;
use Illuminate\Http\UploadedFile;
use Inertia\Testing\AssertableInertia;
use Spatie\MediaLibrary\MediaCollections\Models\Media;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\patch;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;

it('brings what the Media library plugin boots with', function () {
    TestCase::assertPluginConforms('media-library', base_path('../../../plugins/media-library/php/resources/js/halogen'));
});

it('shows the photo that the community team adds to a meetup', function () {
    actAs(Role::Moderator);
    $meetup = Meetup::query()->whereDoesntHave('media')->where('starts_at', '>', now())->oldest('id')->firstOrFail();
    $crowd = UploadedFile::fake()->image('crowd.png', 64, 48);

    $token = post("/admin/forge/uploads?resource=meetups&field=photos&record={$meetup->id}", ['file' => $crowd], ['Accept' => 'application/json'])->assertOk()->json('token');
    patch("/admin/forge/meetups/{$meetup->id}", [...meetupForm($meetup), 'photos' => [['upload' => $token, 'name' => 'The crowd']]])->assertSessionHasNoErrors();

    expect(get("/admin/forge/meetups/{$meetup->id}")->assertOk()->inertiaProps('record.photos.0.name'))->toBe('The crowd');
    config(['inertia.testing.ensure_pages_exist' => false]);
    get('/admin/forge/meetups')->assertInertia(fn (AssertableInertia $page) => $page
        ->reloadOnly('lazyStates', fn (AssertableInertia $loaded) => $loaded->where("lazyStates.{$meetup->id}.photos.0.name", 'The crowd')->etc())->etc());
});

it('leaves the photos to the editors, on a page that the community team reads', function () {
    $stage = Media::query()->where('name', 'Lan Phan on stage')->sole();
    $rename = "/admin/forge/media-library/{$stage->id}/actions/rename-media";

    actAs(Role::Moderator);
    get('/admin/forge/media-library')->assertOk();
    postJson($rename, ['name' => 'Lan Phan'])->assertForbidden();
    actAs(Role::Editor);
    postJson($rename, ['name' => 'Lan Phan'])->assertRedirect()->assertSessionHasNoErrors();
    expect($stage->refresh()->name)->toBe('Lan Phan');
    foreach ([Role::Author, Role::Contributor, Role::Viewer] as $role) {
        actingAs(persona($role));
        get('/admin/forge/media-library')->assertForbidden();
    }
});

it('calls the page Photos in the language of whoever reads it', function (string $locale, string $label) {
    actingAs(persona(Role::Editor)->forceFill(['locale' => $locale]));

    expect(data_get(get('/admin/forge/media-library')->assertOk()->inertiaProps('panel.navigation'), '*.items.*.label'))->toContain($label);
})->with([['en', 'Photos'], ['vi', 'Ảnh']]);

it('leaves the photos with their meetup when it is duplicated', function () {
    actAs(Role::Moderator);
    $march = Meetup::query()->has('media')->oldest('id')->firstOrFail();
    $photos = $march->getMedia('photos')->count();

    postJson("/admin/forge/meetups/{$march->id}/actions/replicate")->assertRedirect()->assertSessionHasNoErrors();
    $april = Meetup::query()->latest('id')->firstOrFail();
    expect($april->id)->not->toBe($march->id)
        ->and($april->getMedia('photos'))->toBeEmpty()
        ->and($march->refresh()->getMedia('photos'))->toHaveCount($photos);
});

it('loads the plugin\'s module on the page that shows its field alone', function () {
    actAs(Role::Editor);
    $meetup = Meetup::query()->oldest('id')->firstOrFail();

    expect(get('/admin/forge')->assertOk()->getContent())->not->toContain('href="http://localhost/vendor/media-library-panel/');
    expect(get("/admin/forge/meetups/{$meetup->id}/edit")->assertOk()->getContent())
        ->toMatch('~<link rel="modulepreload" href="[^"]*/vendor/media-library-panel/media-library\.js\?id=~')
        ->toMatch('~<link rel="stylesheet" href="[^"]*/vendor/media-library-panel/media-library\.css\?id=~');
});
