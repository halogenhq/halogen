<?php

declare(strict_types=1);

use App\Enums\Role;
use App\Models\User;
use Halogen\Ai\AccessTokens;
use Halogen\Ai\Grant;
use Halogen\Api\Api;
use Halogen\Panel;
use Halogen\React\React;
use Halogen\Schema\AiScope;
use Halogen\Testing\HttpCases;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Schema;
use Tests\Releases\LatestPage;
use Tests\Releases\Release;
use Tests\Releases\ReleasePolicy;
use Tests\Releases\ReleaseResource;
use Tests\ServesPanel;

use function Pest\Laravel\withToken;

$cases = HttpCases::read(__DIR__.'/../../../../conformance/http')->only('releases');

beforeEach(function () {
    Schema::create('releases', function (Blueprint $table): void {
        $table->id();
        $table->string('name');
        $table->string('version');
        $table->unsignedInteger('lock_version')->default(0);
    });
    Release::query()->create(['name' => 'Halogen', 'version' => '1.0']);
    Gate::policy(Release::class, ReleasePolicy::class);
    ServesPanel::serve(Panel::make('releases')->renderer(React::class)->accessFor('open-admin')->accessTokens()->api(Api::make())
        ->resources([ReleaseResource::class])->pages([LatestPage::class]));
});

it('answers each case of a column named version as every language does', function (string $case) use ($cases) {
    $cases->run($case, app(), fn (string $role): User => member(Role::from($role)));
})->with($cases->names());

it('shows a column named version in the API, and writes it', function () {
    $token = app(AccessTokens::class)->create('releases', member(Role::Admin), 'A script', Grant::make(AiScope::Read, AiScope::Write))->plainText;

    $read = withToken($token)->getJson('/releases/api/releases/1')->assertOk()->assertJsonPath('version', '1.0');
    withToken($token)->patchJson('/releases/api/releases/1', ['version' => '2.0'], ['If-Match' => (string) $read->headers->get('ETag')])
        ->assertOk()->assertJsonPath('version', '2.0');
});
