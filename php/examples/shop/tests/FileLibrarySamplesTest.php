<?php

declare(strict_types=1);

use App\Enums\Role;
use App\Models\Asset;
use App\Models\Campaign;
use App\Models\Folder;
use Docs\Library\AssetPolicy;
use Docs\Library\AssetResource;
use Docs\Library\AtOnce;
use Docs\Library\CampaignResource;
use Docs\Library\FolderResource;
use Docs\Policies\StorePolicy;
use Illuminate\Http\UploadedFile;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Storage;
use Tests\ServesPanel;

use function Pest\Laravel\getJson;
use function Pest\Laravel\post;

// The samples of docs/resources/file-library.md.

it('uploads a picture from a campaign that others choose and no one deletes', function () {
    Storage::fake('public');
    Gate::policy(Asset::class, AssetPolicy::class);
    Gate::policy(Folder::class, StorePolicy::class);
    Gate::policy(Campaign::class, StorePolicy::class);
    ServesPanel::serve(ServesPanel::panel()->resources([AssetResource::class, FolderResource::class, CampaignResource::class]));
    ServesPanel::signIn(Role::Admin);
    $picture = '/admin/campaigns/fields/picture_id';

    $token = post('/admin/uploads?resource=assets&field=file', ['file' => UploadedFile::fake()->image('sale.png', 32, 24)], ['Accept' => 'application/json'])->assertOk()->json('token');
    post("{$picture}/option-form", ['title' => 'Summer sale', 'file' => $token])->assertSessionHasNoErrors()->assertRedirect();
    $asset = Asset::query()->sole();
    expect($asset->file)->toStartWith('library/');
    Storage::disk('public')->assertExists($asset->file);

    getJson("{$picture}/table")->assertOk()
        ->assertJsonPath('options.0.label', 'Summer sale')
        ->assertJsonPath('records.data.0.file', Storage::disk('public')->url($asset->file));

    post('/admin/campaigns', ['name' => 'July letter', 'picture_id' => $asset->getKey()])->assertSessionHasNoErrors()->assertRedirect();
    post('/admin/assets/1/actions/delete')->assertConflict();
    expect(Asset::query()->count())->toBe(1);
    Storage::disk('public')->assertExists($asset->file);
});

it('adds several pictures at once under the names of their files', function () {
    Storage::fake('public');
    Gate::policy(Asset::class, AssetPolicy::class);
    Gate::policy(Folder::class, StorePolicy::class);
    ServesPanel::serve(ServesPanel::panel()->resources([AtOnce\AssetResource::class, FolderResource::class]));
    ServesPanel::signIn(Role::Staff);

    $tokens = array_map(
        fn (string $name) => post('/admin/uploads?resource=assets&action=upload-pictures&field=pictures', ['file' => UploadedFile::fake()->image($name, 32, 24)], ['Accept' => 'application/json'])->assertOk()->json('token'),
        ['Summer sale.png', 'Winter sale.png'],
    );
    post('/admin/assets/actions/upload-pictures', ['pictures' => $tokens])->assertSessionHasNoErrors()->assertRedirect();

    $added = Asset::query()->orderBy('title')->get();
    expect($added->pluck('title')->all())->toBe(['Summer sale', 'Winter sale'])
        ->and($added->pluck('file')->all())->each->toStartWith('library/');
    Storage::disk('public')->assertExists($added->pluck('file')->all());
});
