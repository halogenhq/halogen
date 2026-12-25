<?php

declare(strict_types=1);

namespace Halogen\Permissions\Tests;

use Halogen\Permissions\RoleResource;
use Halogen\Permissions\TenantTeamResolver;
use Halogen\Schema\RecordAbility;
use Halogen\Schema\Status;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Testing\ResourceTester;
use Illuminate\Foundation\Application;
use Illuminate\Support\Facades\Gate;
use PHPUnit\Framework\Attributes\RunTestsInSeparateProcesses;
use Spatie\Permission\Models\Role;

/** A panel whose tenants are Spatie's teams, whose tables have a column that the other tests' don't. */
#[RunTestsInSeparateProcesses]
final class TenantsTest extends TestCase
{
    protected const string PANEL = NewsroomPanelProvider::class;

    private Publication $forge;

    private Publication $anvil;

    private Role $superAdmin;

    /** @param Application $app */
    protected function resolveApplicationConfiguration($app): void
    {
        parent::resolveApplicationConfiguration($app);
        // Before Spatie's provider reads it.
        $app->make('config')->set(['permission.teams' => true, 'permission.team_resolver' => TenantTeamResolver::class]);
    }

    protected function setUp(): void
    {
        parent::setUp();
        $this->forge = Publication::query()->create(['name' => 'The Forge']);
        $this->anvil = Publication::query()->create(['name' => 'The Anvil']);
        $this->superAdmin = $this->role('super-admin', []);
        $this->give('Ada', $this->forge, $this->superAdmin);
    }

    public function test_the_panel_boots(): void
    {
        $this->assertPanelBoots('newsroom');
    }

    public function test_a_role_belongs_to_its_tenant(): void
    {
        $this->give('Cam', $this->forge, $this->roleOf($this->forge, 'writer', self::WRITER));
        $this->actingAs(Member::named('Ada'));

        $this->roles($this->forge)->store(['name' => 'editor', 'abilities' => []])->assertNotified(Status::Success);
        $editor = Role::query()->where('name', 'editor')->sole();
        $this->assertEquals($this->forge->id, $editor->getAttribute('team_id'));
        $this->roles($this->forge)->index()->assertCanSeeTableRecords($editor, $this->superAdmin);
        // Ada is a super admin in The Forge alone.
        $this->get("/newsroom/{$this->anvil->id}/roles")->assertForbidden();

        $this->give('Ada', $this->anvil, $this->superAdmin);
        $this->roles($this->anvil)->index()->assertCanSeeTableRecords($this->superAdmin)->assertCanNotSeeTableRecords($editor);
        $this->get("/newsroom/{$this->anvil->id}/roles/{$editor->id}/edit")->assertNotFound();
        $this->roles($this->anvil)->update($editor, ['name' => 'taken', 'abilities' => []]);
        $this->assertSame('editor', $editor->refresh()->name);
        $this->members($this->anvil)->callAction('assign-roles', Member::named('Dan'), ['give' => [(string) $editor->id], 'take' => []])->assertInvalid('give');

        $this->flushSession();
        $this->actingAs(Member::named('Cam'));
        $this->get("/newsroom/{$this->forge->id}/posts")->assertOk();
        $this->get("/newsroom/{$this->anvil->id}/posts")->assertForbidden();
    }

    public function test_the_roles_action_gives_a_role_under_its_tenant_alone(): void
    {
        $writer = $this->roleOf($this->forge, 'writer', self::WRITER);
        $dan = Member::named('Dan');
        $this->actingAs(Member::named('Ada'));

        $this->members($this->forge)->callAction('assign-roles', $dan, ['give' => [(string) $writer->id], 'take' => []])->assertNotified(Status::Success);

        $this->assertDatabaseHas('model_has_roles', ['model_id' => $dan->id, 'role_id' => $writer->id, 'team_id' => $this->forge->id]);
        $this->assertDatabaseMissing('model_has_roles', ['model_id' => $dan->id, 'team_id' => $this->anvil->id]);
        $this->panel('newsroom', $this->forge)->list("members?filter[roles]={$writer->id}")->assertCanSeeTableRecords($dan)->assertCountTableRecords(1);
    }

    public function test_only_a_super_admin_changes_the_whole_applications_roles(): void
    {
        $staff = $this->role('staff', ['PostPolicy::view_any']);
        $this->give('Bao', $this->forge, $this->roleOf($this->forge, 'editor', self::EDITOR));
        $this->actingAs(Member::named('Bao'));

        $this->roles($this->forge)->index()
            ->assertCanSeeTableRecords($staff)
            ->assertRecordForbidden(RecordAbility::Update, $staff)
            ->assertRecordForbidden(RecordAbility::Delete, $staff);
        $this->roles($this->forge)->update($staff, ['name' => 'everyone', 'abilities' => []]);
        $this->roles($this->forge)->callAction('delete', $staff);
        $this->assertSame('staff', $staff->refresh()->name);
        // It may be given, since Bao holds what it grants.
        $this->members($this->forge)->callAction('assign-roles', Member::named('Dan'), ['give' => [(string) $staff->id], 'take' => []])->assertNotified(Status::Success);

        $this->flushSession();
        $this->actingAs(Member::named('Ada'));
        $this->roles($this->forge)->update($staff, ['name' => 'everyone', 'abilities' => []])->assertNotified(Status::Success);
        $this->assertSame('everyone', $staff->refresh()->name);
    }

    public function test_a_tenants_role_of_the_super_admins_name_grants_nothing_more(): void
    {
        $this->superAdmin->delete();
        $this->give('Cam', $this->forge, $this->roleOf($this->forge, 'super-admin', []));
        $this->actingAs(Member::named('Cam'));

        $this->get("/newsroom/{$this->forge->id}/posts")->assertForbidden();
        $this->get("/newsroom/{$this->forge->id}/roles")->assertForbidden();
    }

    public function test_the_policy_decides_alone_before_the_tenant_is_known(): void
    {
        $this->actingAs(Member::named('Stray'));
        $this->give('Stray', $this->forge, $this->superAdmin);
        $this->get("/newsroom/{$this->forge->id}/posts")->assertForbidden();

        $this->flushSession();
        $this->actingAs(Member::named('Ada'));
        $this->assertTrue(Gate::denies('viewAny', Role::class));
    }

    public function test_a_team_chosen_before_the_tenant_gives_way_to_it(): void
    {
        $this->give('Ada', $this->anvil, $this->superAdmin);
        $this->app?->forgetScopedInstances();
        // As a middleware of the application's does, from its session.
        setPermissionsTeamId($this->anvil);
        $this->assertEquals($this->anvil->id, getPermissionsTeamId());

        app(CurrentTenant::class)->run('newsroom', $this->forge, function (): void {
            $this->assertEquals($this->forge->id, getPermissionsTeamId());
            // A choice under a tenant is the application's own, as in a hook that writes another tenant's roles.
            setPermissionsTeamId($this->anvil);
            $this->assertEquals($this->anvil->id, getPermissionsTeamId());
            setPermissionsTeamId(null);
            $this->assertEquals($this->forge->id, getPermissionsTeamId());
        });
        $this->app?->forgetScopedInstances();
        $this->assertNull(getPermissionsTeamId());
    }

    private function give(string $name, Publication $to, Role $role): void
    {
        $this->under($to, fn () => Member::named($name)->assignRole($role));
    }

    /** @param list<string> $abilities */
    private function roleOf(Publication $publication, string $name, array $abilities): Role
    {
        return $this->under($publication, function () use ($publication, $name, $abilities): Role {
            $role = $this->role($name, $abilities);
            $role->forceFill(['team_id' => $publication->id])->save();

            return $role;
        });
    }

    /**
     * @template T
     *
     * @param  callable(): T  $run
     * @return T
     */
    private function under(Publication $publication, callable $run): mixed
    {
        setPermissionsTeamId($publication);
        try {
            return $run();
        } finally {
            setPermissionsTeamId(null);
        }
    }

    private function roles(Publication $of): ResourceTester
    {
        return $this->panel('newsroom', $of)->resource(RoleResource::class);
    }

    private function members(Publication $of): ResourceTester
    {
        return $this->panel('newsroom', $of)->resource(MemberResource::class);
    }
}
