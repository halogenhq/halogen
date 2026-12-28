<?php

declare(strict_types=1);

namespace Halogen\Permissions\Tests;

use Halogen\ActivityLog\ActivityLogEntry;
use Halogen\Ai\AccessTokens;
use Halogen\Ai\Grant;
use Halogen\Permissions\RoleResource;
use Halogen\Schema\AiScope;
use Halogen\Schema\RecordAbility;
use Halogen\Schema\Status;
use Halogen\Testing\McpTester;
use Halogen\Testing\PanelResponse;
use Halogen\Testing\ResourceTester;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Gate;
use RuntimeException;
use Spatie\Permission\Models\Permission;
use Spatie\Permission\Models\Role;

final class PermissionsTest extends TestCase
{
    private Role $superAdmin;

    private Role $editor;

    private Role $writer;

    protected function setUp(): void
    {
        parent::setUp();
        $this->superAdmin = $this->role('super-admin', []);
        $this->editor = $this->role('editor', self::EDITOR);
        $this->writer = $this->role('writer', self::WRITER);
        Member::named('Ada')->assignRole($this->superAdmin);
        Member::named('Bao')->assignRole($this->editor);
        Member::named('Cam')->assignRole($this->writer);
        Member::named('Dan');
    }

    public function test_the_plugin_conforms(): void
    {
        $this->assertPluginConforms('permissions');
        $this->assertPanelBoots();
    }

    public function test_a_super_admin_holds_every_ability_and_the_policy_still_decides(): void
    {
        $theirs = Post::query()->create(['title' => 'Theirs', 'member_id' => Member::named('Cam')->id, 'published' => true]);
        $own = Post::query()->create(['title' => 'Own', 'member_id' => Member::named('Ada')->id]);
        $this->actingAs(Member::named('Ada'));

        $this->posts()->update($own, ['title' => 'Edited']);
        $this->posts()->update($theirs, ['title' => 'Edited'])->assertNotified(Status::Danger);
        $this->posts()->index()
            ->assertRecordAllowed(RecordAbility::Delete, $own)
            ->assertRecordForbidden(RecordAbility::Delete, $theirs);

        $this->assertSame(['Edited', 'Theirs'], [$own->refresh()->title, $theirs->refresh()->title]);
    }

    public function test_an_ability_that_no_role_holds_is_denied_and_a_grant_still_meets_the_policy(): void
    {
        $post = Post::query()->create(['title' => 'Launch', 'member_id' => Member::named('Dan')->id]);
        $this->actingAs(Member::named('Dan'));
        $this->get('/admin/posts')->assertForbidden();

        $this->flushSession();
        $this->actingAs(Member::named('Cam'));
        $this->posts()->index()->assertCanSeeTableRecords($post)->assertRecordForbidden(RecordAbility::Update, $post);
        $this->posts()->update($post, ['title' => 'Taken'])->assertNotified(Status::Danger);
        $this->get('/admin/posts/create')->assertForbidden();
        $this->get('/admin/roles')->assertForbidden();
        $this->assertSame('Launch', $post->refresh()->title);
    }

    public function test_what_spatie_gave_a_user_without_a_role_counts_too(): void
    {
        $dan = Member::named('Dan');
        $dan->givePermissionTo('Gate::open_admin', 'PostPolicy::view_any');
        $this->actingAs($dan);

        $this->get('/admin/posts')->assertOk();
        $this->get('/admin/members')->assertForbidden();
    }

    public function test_an_editor_gives_and_takes_only_the_abilities_that_they_hold(): void
    {
        $this->actingAs(Member::named('Bao'));

        $this->roles()->update($this->writer, ['name' => 'writer', 'abilities' => [...self::WRITER, 'PostPolicy::create']])->assertInvalid('abilities');
        $this->assertHolds(self::WRITER, $this->writer);

        // The disabled ones stay, though the request leaves them out.
        $this->roles()->update($this->writer, ['name' => 'writer', 'abilities' => ['RolePolicy::view_any']])->assertNotified(Status::Success);
        $this->assertHolds(['PostPolicy::delete', 'PostPolicy::update', 'PostPolicy::view', 'RolePolicy::view_any'], $this->writer);

        $this->roles()->store(['name' => 'reviewer', 'abilities' => ['PostPolicy::create']])->assertInvalid('abilities');
        $this->assertSame(0, Role::query()->where('name', 'reviewer')->count());
        $this->roles()->store(['name' => 'reviewer', 'abilities' => ['PostPolicy::view_any']])->assertNotified(Status::Success);
        $this->assertHolds(['PostPolicy::view_any'], Role::query()->where('name', 'reviewer')->sole());
    }

    public function test_the_matrix_groups_what_the_panel_checks_and_disables_what_the_editor_lacks(): void
    {
        $old = Permission::create(['name' => 'OldPolicy::view_any']);
        $this->writer->givePermissionTo($old);
        $this->actingAs(Member::named('Bao'));

        $list = $this->getJson("/admin/roles/fields/abilities/options?record={$this->writer->id}")->assertOk();
        /** @var array<string, list<array{label: string, value: string}>> $groups */
        $groups = array_column($list->json('optionGroups'), 'options', 'label');
        $labels = array_map(fn (array $options): array => array_column($options, 'label', 'value'), $groups);
        $this->assertSame(['Laravel', 'Members', 'Posts', 'Roles', 'No longer checked'], array_keys($labels));
        $this->assertSame(['Gate::open_admin' => 'Open admin', 'PostPolicy::create' => 'Create posts'], $labels['Laravel']);
        $this->assertSame(['PostPolicy::view_any' => 'List', 'PostPolicy::view' => 'View', 'PostPolicy::update' => 'Edit', 'PostPolicy::delete' => 'Delete'], $labels['Posts']);
        $this->assertSame(['OldPolicy::view_any' => 'List old'], $labels['No longer checked']);
        $this->assertEqualsCanonicalizing(['MemberPolicy::create', 'MemberPolicy::delete', 'PostPolicy::create', 'PostPolicy::view', 'PostPolicy::update', 'PostPolicy::delete', 'OldPolicy::view_any'], $list->json('disabledOptions'));

        $this->flushSession();
        $this->actingAs(Member::named('Ada'));
        $this->roles()->update($this->writer, ['name' => 'writer', 'abilities' => self::WRITER])->assertNotified(Status::Success);
        $this->assertHolds(self::WRITER, $this->writer);
    }

    public function test_an_editor_deletes_a_role_only_when_they_hold_each_of_its_abilities(): void
    {
        $reader = $this->role('reader', ['PostPolicy::view_any']);
        $this->actingAs(Member::named('Bao'));

        $this->roles()->index()
            ->assertRecordAllowed(RecordAbility::Delete, $reader)
            ->assertRecordForbidden(RecordAbility::Delete, $this->writer)
            ->assertRecordForbidden(RecordAbility::Delete, $this->superAdmin);
        $this->roles()->callAction('delete', $this->writer)->assertForbidden();
        $this->roles()->callAction('delete', $reader);
        $this->assertSame(['editor', 'super-admin', 'writer'], Role::query()->orderBy('name')->pluck('name')->all());

        $this->flushSession();
        $this->actingAs(Member::named('Ada'));
        $this->roles()->callAction('delete', $this->writer);
        $this->assertSame([], Member::named('Cam')->roles()->pluck('name')->all());
    }

    public function test_nobody_renames_or_deletes_the_super_admin_role_and_only_its_holders_change_it(): void
    {
        $this->actingAs(Member::named('Bao'));
        $this->get("/admin/roles/{$this->superAdmin->id}/edit")->assertForbidden();
        $this->roles()->store(['name' => 'Super-Admin ', 'abilities' => []])->assertInvalid('name');
        $this->roles()->update($this->writer, ['name' => 'super-admin', 'abilities' => self::WRITER])->assertInvalid('name');

        $this->flushSession();
        $this->actingAs(Member::named('Ada'));
        $this->roles()->edit($this->superAdmin);
        $this->roles()->update($this->superAdmin, ['name' => 'boss', 'abilities' => []])->assertInvalid(['name' => 'The super-admin role keeps its name.']);
        $this->roles()->callAction('delete', $this->superAdmin)->assertForbidden();
        $this->assertSame('super-admin', $this->superAdmin->refresh()->name);
    }

    public function test_two_roles_never_share_a_name(): void
    {
        $this->actingAs(Member::named('Ada'));

        $this->roles()->store(['name' => 'writer', 'abilities' => []])->assertInvalid('name');
        $this->roles()->update($this->editor, ['name' => 'writer', 'abilities' => self::EDITOR])->assertInvalid('name');
        $this->roles()->update($this->editor, ['name' => 'staff editor', 'abilities' => self::EDITOR])->assertNotified(Status::Success);
        $this->assertSame('staff editor', $this->editor->refresh()->name);
    }

    public function test_an_editor_gives_and_takes_only_the_roles_whose_abilities_they_hold(): void
    {
        $dan = Member::named('Dan');
        $this->actingAs(Member::named('Bao'));

        $this->assign($dan, give: [$this->writer])->assertInvalid(['give' => 'You can\'t give the writer role: you don\'t hold each of its abilities.']);
        $this->assign($dan, give: [$this->superAdmin])->assertInvalid(['give' => 'Only a super admin gives or changes the super-admin role.']);
        $this->assign(Member::named('Cam'), take: [$this->writer])->assertInvalid('take');
        $this->assign(Member::named('Bao'), give: [$this->superAdmin])->assertInvalid('give');
        $this->assertSame([[], ['writer'], ['editor']], array_map(fn (string $name): array => Member::named($name)->roles()->pluck('name')->all(), ['Dan', 'Cam', 'Bao']));

        $this->assign($dan, give: [$this->editor])->assertNotified(Status::Success, 'Roles saved.');
        $this->assertTrue($dan->refresh()->hasRole('editor'));
        $this->assign($dan, take: [$this->editor])->assertNotified(Status::Success);
        $this->assertFalse($dan->refresh()->hasRole('editor'));
    }

    public function test_the_super_admin_role_keeps_its_last_holder(): void
    {
        [$ada, $bao] = [Member::named('Ada'), Member::named('Bao')];
        $this->actingAs($ada);

        $this->assign($ada, take: [$this->superAdmin])->assertInvalid(['take' => 'The super-admin role keeps its last holder.']);
        $this->assign($bao, give: [$this->superAdmin], take: [$this->editor])->assertNotified(Status::Success);
        $this->members()->callBulkAction('assign-roles-in-bulk', [$ada, $bao], ['give' => [], 'take' => [(string) $this->superAdmin->id]]);

        $this->assertSame([[], ['super-admin']], [$ada->refresh()->roles()->pluck('name')->all(), $bao->refresh()->roles()->pluck('name')->all()]);
    }

    public function test_the_log_names_the_roles_that_a_user_was_given(): void
    {
        [$cam, $dan] = [Member::named('Cam'), Member::named('Dan')];
        $this->actingAs(Member::named('Ada'));

        $this->assign($cam, give: [$this->editor], take: [$this->writer]);
        $this->assign($cam, give: [$this->editor]);
        $this->members()->callBulkAction('assign-roles-in-bulk', [$cam, $dan], ['give' => [(string) $this->editor->id], 'take' => []]);
        $this->roles()->update($this->writer, ['name' => 'writer', 'abilities' => ['PostPolicy::view_any']]);

        $entries = ActivityLogEntry::query()->orderBy('id')->get()->map(fn (ActivityLogEntry $entry): array => [$entry->event, $entry->record_key, $entry->changes]);
        $change = fn (array $old, array $new): array => [['field' => 'roles', 'label' => 'Roles', 'old' => $old, 'new' => $new]];
        $this->assertEquals([
            ['assign-roles', (string) $cam->id, $change(['writer'], ['editor'])],
            ['assign-roles', (string) $cam->id, []],
            ['assign-roles-in-bulk', (string) $cam->id, []],
            ['assign-roles-in-bulk', (string) $dan->id, $change([], ['editor'])],
            ['updated', (string) $this->writer->id, [['field' => 'abilities', 'old' => collect(self::WRITER)->sort()->values()->all(), 'new' => ['PostPolicy::view_any']]]],
        ], $entries->all());
    }

    public function test_the_lists_show_the_roles_of_each_user_and_what_each_role_grants(): void
    {
        [$bao, $cam] = [Member::named('Bao'), Member::named('Cam')];
        $cam->assignRole($this->editor);
        $this->actingAs(Member::named('Ada'));

        $this->assertSame(['roles' => 'editor, writer'], $this->loaded('members')[$cam->id]);
        $this->assertSame(['roles' => 'editor'], $this->loaded('members')[$bao->id]);
        $this->panel()->list('members?'.http_build_query(['filter' => ['roles' => [(string) $this->writer->id]]]))
            ->assertCanSeeTableRecords($cam)->assertCanNotSeeTableRecords($bao, Member::named('Dan'));
        $this->panel()->list('members?'.http_build_query(['filter' => ['roles' => ['nothing']]]));
        $this->assertSame(['abilities' => count(self::EDITOR), 'users' => 2], $this->loaded('roles')[$this->editor->id]);
        $this->assertSame(['abilities' => count(self::WRITER), 'users' => 1], $this->loaded('roles')[$this->writer->id]);
    }

    public function test_spaties_cache_is_cleared_once_a_change_is_saved(): void
    {
        $this->assertFalse(Member::named('Cam')->can('RolePolicy::view_any'));
        $key = config()->string('permission.cache.key');
        $stale = Cache::get($key);
        // Another request fills the cache before this one commits.
        ActivityLogEntry::created(fn (): bool => Cache::put($key, $stale));
        $this->actingAs(Member::named('Ada'));

        $this->roles()->update($this->writer, ['name' => 'writer', 'abilities' => [...self::WRITER, 'RolePolicy::view_any']])->assertSaved();
        $this->assertTrue(Member::named('Cam')->can('RolePolicy::view_any'));

        $this->roles()->callAction('delete', $this->writer)->assertSaved();
        $this->assertFalse(Member::named('Cam')->can('RolePolicy::view_any'));
    }

    public function test_spaties_cache_is_cleared_after_a_change_that_fails(): void
    {
        ActivityLogEntry::created(function (): never {
            $this->assertTrue(Member::named('Cam')->can('RolePolicy::view_any'));

            throw new RuntimeException('The log is full.');
        });
        $this->actingAs(Member::named('Ada'));

        $this->roles()->update($this->writer, ['name' => 'writer', 'abilities' => [...self::WRITER, 'RolePolicy::view_any']])->assertNotified(Status::Danger);

        $this->assertHolds(self::WRITER, $this->writer);
        $this->assertFalse(Member::named('Cam')->can('RolePolicy::view_any'));
    }

    public function test_the_tables_decide_where_spaties_cache_is_stale(): void
    {
        $this->assertTrue(Member::named('Cam')->can('PostPolicy::view_any'));
        DB::table('role_has_permissions')->where('role_id', $this->writer->id)->delete();
        $this->actingAs(Member::named('Cam'));

        $this->get('/admin/posts')->assertForbidden();
    }

    public function test_the_tools_ask_the_same(): void
    {
        $mcp = fn (string $name): McpTester => $this->panel()->mcp(app(AccessTokens::class)->create('admin', Member::named($name), 'A script', Grant::make(...AiScope::cases()))->plainText);
        $bao = $mcp('Bao');

        $this->assertSame(['describe-resources', 'list-records', 'get-record'], $bao->tools());
        $this->assertStringContainsString('RolePolicy::view_any', (string) $bao->tool('get-record', ['resource' => 'roles', 'key' => (string) $this->editor->id])->assertJsonPath('result.isError', false)->getContent());
        $bao->tool('list-records', ['resource' => 'posts'])->assertJsonPath('result.isError', false);

        $cam = $mcp('Cam');
        $this->assertStringNotContainsString('"roles"', (string) $cam->tool('describe-resources')->getContent());
        $cam->tool('list-records', ['resource' => 'roles'])->assertJsonPath('result.isError', true);
        $cam->tool('get-record', ['resource' => 'members', 'key' => '1'])->assertJsonPath('result.isError', true);
    }

    public function test_the_role_policy_holds_outside_the_panel_too(): void
    {
        $this->assertTrue(Gate::forUser(Member::named('Bao'))->denies('update', $this->superAdmin));
        $this->assertTrue(Gate::forUser(Member::named('Cam'))->denies('viewAny', Role::class));
        $this->assertTrue(Gate::forUser(Member::named('Dan'))->denies('delete', $this->writer));
    }

    public function test_the_plugin_speaks_vietnamese(): void
    {
        $texts = [];
        foreach (glob(__DIR__.'/../src/*.php') ?: [] as $file) {
            preg_match_all("/(?:__|trans\\(\\)->string)\\('((?:[^'\\\\]|\\\\.)*)'/", (string) file_get_contents($file), $found);
            $texts = [...$texts, ...array_map(stripslashes(...), $found[1])];
        }
        $translated = array_keys((array) json_decode((string) file_get_contents(__DIR__.'/../lang/vi.json'), true));

        $this->assertEqualsCanonicalizing(array_values(array_unique($texts)), $translated);
        $this->app?->setLocale('vi');
        $this->actingAs(Member::named('Ada'));
        $this->get('/admin/roles')->assertOk()->assertSee(json_encode('Vai trò') ?: '', false);
    }

    /** @return array<array<string, mixed>> What the columns load after the page, by record. */
    private function loaded(string $slug): array
    {
        $version = $this->panel()->get($slug)->version;

        /** @var array<array<string, mixed>> */
        return $this->getJson("/admin/{$slug}", ['X-Inertia' => 'true', 'X-Inertia-Version' => $version, 'X-Inertia-Partial-Component' => 'Halogen/Resources/Index', 'X-Inertia-Partial-Data' => 'lazyStates'])->json('props.lazyStates');
    }

    /**
     * @param  list<Role>  $give
     * @param  list<Role>  $take
     */
    private function assign(Member $member, array $give = [], array $take = []): PanelResponse
    {
        $keys = fn (Role $role): string => (string) $role->id;

        return $this->members()->callAction('assign-roles', $member, ['give' => array_map($keys, $give), 'take' => array_map($keys, $take)]);
    }

    /** @param list<string> $abilities */
    private function assertHolds(array $abilities, Role $role): void
    {
        $this->assertSame(collect($abilities)->sort()->values()->all(), $role->permissions()->orderBy('name')->pluck('name')->sort()->values()->all());
    }

    private function roles(): ResourceTester
    {
        return $this->panel()->resource(RoleResource::class);
    }

    private function members(): ResourceTester
    {
        return $this->panel()->resource(MemberResource::class);
    }

    private function posts(): ResourceTester
    {
        return $this->panel()->resource(PostResource::class);
    }
}
