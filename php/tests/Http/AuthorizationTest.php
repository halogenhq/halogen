<?php

declare(strict_types=1);

use Halogen\Authorization\AbilityList;
use Halogen\Authorization\AbilitySubject;
use Halogen\Authorization\PanelAbilities;
use Halogen\Authorization\PanelAbility;
use Halogen\Authorization\PolicyAbility;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Panels;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\Fixtures\Models\User;
use Halogen\Tests\Fixtures\Policies\PostPolicy;
use Halogen\Tests\Fixtures\Studio\Rival\PostPolicy as RivalPolicy;
use Halogen\Tests\StudioTestCase;
use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Support\Facades\Gate;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\post;

uses(StudioTestCase::class);

/** @param Closure(User, PolicyAbility): ?bool ...$hooks */
function hooked(Closure ...$hooks): void
{
    /** @var list<Closure(Authenticatable, PolicyAbility): ?bool> $hooks */
    app(Panels::class)->get('studio')->extensions->authorizers = $hooks;
}

function studioAbilities(): PanelAbilities
{
    app()->instance(PanelDefinition::class, app(Panels::class)->get('studio'));
    app()->forgetScopedInstances();

    return app(PanelAbilities::class);
}

/** @return list<string> */
function namesOf(AbilitySubject $subject, ?string $slug): array
{
    return array_values(array_map(fn (PanelAbility $one): string => $one->ability->name, array_filter(studioAbilities()->all(), fn (PanelAbility $one): bool => $one->subject === $subject && $one->slug === $slug)));
}

it('lists each check once, under what it protects', function () {
    actingAs(user('proofreader'));

    expect(namesOf(AbilitySubject::Panel, null))->toBe(['Gate::open_admin', 'Gate::change_settings'])
        ->and(namesOf(AbilitySubject::Resource, 'sketches'))->toBe(['PostPolicy::view_any', 'PostPolicy::create', 'PostPolicy::view', 'PostPolicy::update', 'PostPolicy::delete', 'PostPolicy::feature'])
        ->and(namesOf(AbilitySubject::Page, 'site/settings'))->toBe(['Gate::open_settings', 'Gate::change_settings', 'Gate::see_fee']);
    $first = array_find(studioAbilities()->all(), fn (PanelAbility $one): bool => $one->slug === 'stories');
    expect($first?->label)->toBe('posts')
        ->and([$first->ability->owner ?? '', $first->ability->method ?? '', $first?->ability->takesRecord])->toBe(['PostPolicy', 'view_any', false]);
});

it('says what a user may do, unless only a record tells', function () {
    $may = function (User $user, string $slug, string $name): ?bool {
        $abilities = studioAbilities();
        $ability = array_find($abilities->all(), fn (PanelAbility $one): bool => $one->slug === $slug && $one->ability->name === $name);

        return $ability === null ? throw new LogicException("No {$name}.") : $abilities->allows($user, $ability);
    };
    $editor = user('editor');
    $admin = user('admin', 'admin@example.com');

    expect($may($editor, 'sketches', 'PostPolicy::feature'))->toBeFalse()
        ->and($may($admin, 'sketches', 'PostPolicy::feature'))->toBeTrue()
        ->and($may($admin, 'sketches', 'PostPolicy::update'))->toBeNull()
        ->and($may($editor, 'site/settings', 'Gate::change_settings'))->toBeFalse()
        ->and(studioAbilities()->allows($admin, new PanelAbility(AbilitySubject::Resource, 'others', 'others', new PolicyAbility('PostPolicy', 'view_any'), 'viewAny', Post::class)))->toBeNull();
    hooked(fn (User $user, PolicyAbility $ability): ?bool => $ability->name === 'PostPolicy::feature' ? $user->role === 'editor' : null);
    expect($may($editor, 'sketches', 'PostPolicy::feature'))->toBeTrue()
        ->and($may($admin, 'sketches', 'PostPolicy::feature'))->toBeFalse();
});

it('answers before the policies and the gate, and the first that answers wins', function () {
    $id = article()->id;
    $asked = [];
    hooked(
        function (User $user, PolicyAbility $ability) use (&$asked): ?bool {
            $asked[] = $ability->name;

            return match ($ability->name) {
                'PostPolicy::update', 'Gate::open_settings' => false,
                'PostPolicy::delete' => true,
                default => null,
            };
        },
        fn (User $user, PolicyAbility $ability): ?bool => $ability->name === 'PostPolicy::update' ? true : null,
    );
    actingAs(user('editor'));

    get('/studio/stories')->assertOk();
    expect(array_count_values($asked)['PostPolicy::update'])->toBe(1);
    get("/studio/stories/{$id}/edit")->assertForbidden();
    get('/studio/site/settings')->assertForbidden();
    post("/studio/stories/{$id}/actions/delete")->assertRedirect();
    expect(Post::query()->find($id))->toBeNull();
});

it('closes the panel itself, and leaves a guest to the login', function () {
    $users = [];
    hooked(function (User $user, PolicyAbility $ability) use (&$users): ?bool {
        $users[] = $user->name;

        return $ability->name === 'Gate::open_admin' ? false : null;
    });
    get('/studio/stories')->assertRedirect('/studio/login');
    expect($users)->toBe([]);
    actingAs(user('editor'));
    get('/studio/stories')->assertForbidden();
    expect($users)->toBe(['Ada Lovelace']);
});

it('allows nothing that no policy and no gate has', function () {
    hooked(fn (User $user, PolicyAbility $ability): bool => true);
    config(['app.debug' => false]);
    Gate::policy(Post::class, RivalPolicy::class);
    $id = article()->id;
    actingAs(user('editor'));

    get('/studio/stories')->assertOk();
    get("/studio/stories/{$id}/edit")->assertForbidden();
});

it('refuses two checks of one name', function () {
    Gate::policy(User::class, RivalPolicy::class);
    $resources = PanelResources::build(app(Panels::class)->get('studio'), app());
    $problems = app()->make(AbilityList::class, ['panel' => app(Panels::class)->get('studio'), 'resources' => $resources])->problems();

    expect($problems)->toBe([PostPolicy::class.'::viewAny() and '.RivalPolicy::class.'::viewAny() are two checks of the panel with one name, [PostPolicy::view_any]. Rename one, so that a role can hold it alone.']);
});

describe('the error page of a refusal', function () {
    $propsAt = fn (string $path): array => (array) data_get(pageOf(get($path)->assertForbidden()), 'props');

    it('names the policy to check in debug, and nothing of it otherwise', function (bool $isDebug) use ($propsAt) {
        config(['app.debug' => $isDebug]);
        $id = article()->id;
        actingAs($user = user('guest-writer'));
        $list = $propsAt('/studio/stories');
        $user->update(['role' => 'proofreader']);
        $record = $propsAt("/studio/stories/{$id}/edit");

        if ($isDebug) {
            expect((array) $list['denial'])->toBe(['label' => 'Posts', 'policyMethod' => 'PostPolicy::viewAny()'])
                ->and((array) $record['denial'])->toBe(['policyMethod' => 'PostPolicy::update()']);
        } else {
            expect($list)->not->toHaveKey('denial')->and($record)->not->toHaveKey('denial');
        }
    })->with(['in debug' => true, 'in production' => false]);

    it('names the resource of the page, though another has its model', function () use ($propsAt) {
        config(['app.debug' => true]);
        actingAs(user('guest-writer'));
        expect((array) $propsAt('/studio/site/tags')['denial'])->toBe(['label' => 'Tags', 'policyMethod' => 'PostPolicy::viewAny()']);
    });

    it('names the policy where a hook refuses before it', function (Closure $refuse) use ($propsAt) {
        config(['app.debug' => true]);
        $refuse();
        actingAs(user('editor'));
        expect((array) $propsAt('/studio/stories')['denial'])->toBe(['label' => 'Posts', 'policyMethod' => 'PostPolicy::viewAny()']);
    })->with([
        "the panel's" => [fn () => hooked(fn (User $user, PolicyAbility $ability): ?bool => $ability->name === 'PostPolicy::view_any' ? false : null)],
        "the gate's" => [fn () => Gate::before(fn (User $user, string $ability): ?bool => $ability === 'viewAny' ? false : null)],
    ]);

    it("keeps the policy's status and message", function () {
        config(['app.debug' => true]);
        actingAs(user('editor'));
        Gate::before(fn (User $user, string $ability): ?Response => match ($ability) {
            'viewAny' => Response::deny('Only staff read the stories.'),
            'create' => Response::denyAsNotFound(),
            default => null,
        });
        expect(data_get(pageOf(get('/studio/stories')->assertForbidden()), 'props.error.message'))->toBe('Only staff read the stories.');
        expect((array) data_get(pageOf(get('/studio/stories/create')->assertNotFound()), 'props'))->not->toHaveKey('denial');
    });
});
