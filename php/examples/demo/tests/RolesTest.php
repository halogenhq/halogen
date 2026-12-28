<?php

declare(strict_types=1);

use App\Admin\PersonaRoles;
use App\Enums\Role;
use App\Models\Publication;
use App\Models\User;
use Halogen\ActivityLog\ActivityLogEntry;
use Halogen\Authorization\PanelAbilities;
use Halogen\Tenancy\CurrentTenant;
use Spatie\Permission\Models\Permission;
use Spatie\Permission\Models\Role as SpatieRole;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\postJson;

function roleNamed(string $name): SpatieRole
{
    return SpatieRole::query()->where('name', $name)->sole();
}

/** @return list<string> The roles that the member holds in the title. */
function rolesIn(User $member, Publication $title): array
{
    /** @var list<string> */
    return app(CurrentTenant::class)->run('admin', $title, fn () => $member->unsetRelation('roles')->getRoleNames()->sort()->values()->all());
}

// With the seed's password, since a session is of one.
function hire(Role $role): User
{
    return User::unguarded(fn (): User => User::query()->create(['name' => 'Mai', 'email' => 'mai@example.com', 'password' => persona(Role::Author)->password, 'email_verified_at' => now(), 'app_authentication_secret' => 'KRUGKICGN5ZGOZJ2EBGGS3TIEBKHEYLO', 'role' => $role]))->refresh();
}

/** @return list<string> */
function grantedTo(string $role): array
{
    return array_values(roleNamed($role)->permissions->map(fn (Permission $ability): string => $ability->name)->all());
}

it('brings what the Permissions plugin boots with', function () {
    TestCase::assertPluginConforms('permissions');
});

it("reads a title's abilities in debug mode, whose check runs no default that queries the panel", function () {
    config(['app.debug' => true]);
    // The seed has read them without it.
    app()->forgetScopedInstances();

    // The next number of an issue is a default that reads the title's own.
    expect(app(CurrentTenant::class)->run('admin', magazine(), fn (): array => [...app(PanelAbilities::class)->all()]))->not->toBeEmpty();
});

it('gives each member the role of their persona in every title', function () {
    $writer = persona(Role::Author);
    $anvil = Publication::query()->where('slug', 'anvil')->sole();
    expect(rolesIn($writer, magazine()))->toBe(['author'])->and(rolesIn($writer, $anvil))->toBe(['author']);

    app(CurrentTenant::class)->run('admin', magazine(), fn () => $writer->assignRole('moderator'));
    $writer->forceFill(['role' => Role::Editor])->save();
    expect(rolesIn($writer, magazine()))->toBe(['editor', 'moderator'])->and(rolesIn($writer, $anvil))->toBe(['editor']);

    $hammer = Publication::unguarded(fn (): Publication => Publication::query()->create(['name' => 'The Hammer', 'slug' => 'hammer']));
    expect(rolesIn(persona(Role::Admin), $hammer))->toBe(['admin', PersonaRoles::EDITOR_IN_CHIEF])
        ->and(rolesIn($writer, $hammer))->toBe(['editor']);
    $reader = hire(Role::Viewer);
    expect(rolesIn($reader, $hammer))->toBe(['viewer']);
    $reader->delete();
    expect(rolesIn($reader, $hammer))->toBe([]);
});

it('starts a persona\'s role with every ability but the plugin\'s own', function () {
    expect(grantedTo('author'))->toContain('PostPolicy::create', 'Gate::view_activity')
        ->and(array_filter(grantedTo('author'), fn (string $name): bool => str_starts_with($name, 'RolePolicy::')))->toBe([]);
});

it('narrows with a role what the policies allow, and widens nothing', function (Role $role) {
    $chief = actAs(Role::Admin);
    $member = persona($role);
    $answers = fn (): array => array_filter((array) get("/admin/forge/staff/{$member->id}/access")->assertOk()->inertiaProps('record.abilities'), fn (string $name): bool => ! str_contains($name, 'RolePolicy::'), ARRAY_FILTER_USE_KEY);
    if ($role === Role::Viewer) {
        roleNamed('viewer')->givePermissionTo('Gate::view_activity');
    }
    $theirs = $answers();

    app(PersonaRoles::class)->appointEditorInChief($member);
    expect($answers())->toBe($theirs)->and($chief->id)->not->toBe($member->id);
})->with(array_filter(Role::cases(), fn (Role $role): bool => $role !== Role::Admin));

it('takes the activity log from a role for its members\' next request', function () {
    $viewers = roleNamed('viewer');
    $viewers->givePermissionTo('Gate::view_activity');
    actAs(Role::Viewer);
    get('/admin/forge/activity')->assertOk();

    actAs(Role::Admin);
    get("/admin/forge/roles/{$viewers->id}/edit")->assertOk();
    $narrowed = array_values(array_diff(grantedTo('viewer'), ['Gate::view_activity']));
    patchJson("/admin/forge/roles/{$viewers->id}", ['name' => 'viewer', 'abilities' => $narrowed])->assertRedirect()->assertSessionHasNoErrors();
    expect(grantedTo('viewer'))->not->toContain('Gate::view_activity');
    actAs(Role::Viewer);
    get('/admin/forge/activity')->assertForbidden();
});

it('opens the roles to the editor-in-chief alone', function () {
    foreach ([hire(Role::Admin), persona(Role::Editor), persona(Role::Viewer)] as $member) {
        actingAs($member);
        get('/admin/forge/roles')->assertForbidden();
    }
    actAs(Role::Admin);
    get('/admin/forge/roles')->assertOk();
});

it('gives and takes roles on the Staff list, and keeps the editor-in-chief', function () {
    /** @var TestCase $this */
    $chief = actAs(Role::Admin);
    $writer = persona(Role::Author);
    [$author, $editor, $inChief] = array_map(fn (string $name): string => (string) roleNamed($name)->id, ['author', 'editor', PersonaRoles::EDITOR_IN_CHIEF]);
    $assign = fn (User $member, array $give, array $take = []) => postJson("/admin/forge/staff/{$member->id}/actions/assign-roles", ['give' => $give, 'take' => $take]);

    $assign($writer, [$editor], [$author])->assertRedirect()->assertSessionHasNoErrors();
    expect(rolesIn($writer, magazine()))->toBe(['editor']);
    $given = ActivityLogEntry::query()->where('event', 'assign-roles')->where('record_key', (string) $writer->id)->sole();
    expect($given->user_id)->toBe((string) $chief->id)->and(data_get($given->changes, '0.field'))->toBe('roles');

    forge($this)->list('staff')->assertTableColumnExists('roles')->assertTableFilterExists('roles')->assertRecordActionVisible('assign-roles', $writer)->assertBulkActionVisible('assign-roles-in-bulk');
    $assign($chief, [], [$inChief])->assertJsonValidationErrorFor('take');
    expect(rolesIn($chief, magazine()))->toBe(['admin', PersonaRoles::EDITOR_IN_CHIEF]);

    actingAs(hire(Role::Admin));
    $assign($writer, [$inChief])->assertJsonValidationErrorFor('give');
    $assign($writer, [$author])->assertRedirect()->assertSessionHasNoErrors();
    expect(rolesIn($writer, magazine()))->toBe(['author', 'editor']);
});
