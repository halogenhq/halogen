<?php

declare(strict_types=1);

use Halogen\Assistant\AssistantAccess;
use Halogen\Screens\StoredScreen;
use Halogen\Testing\PanelTester;
use Halogen\Testing\Reply;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Halogen\Tests\Fixtures\Wire\Desk;
use Halogen\Tests\ScreenTestCase;
use Halogen\Tests\WireTestCase;
use Illuminate\Http\Request;
use Illuminate\Session\Store;
use Illuminate\Support\Arr;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Session;
use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\deleteJson;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\postJson;

uses(ScreenTestCase::class);

function enter(Editor $user): void
{
    Session::flush();
    actingAs($user);
}

/** @param TestResponse<Response> $answer */
function savedAt(TestResponse $answer): StoredScreen
{
    $answer->assertRedirect();

    return StoredScreen::query()->findOrFail(basename((string) $answer->headers->get('Location')));
}

/** @return array{string, string} The conversation and the call that showed a screen of one count. */
function showCount(ScreenTestCase $test, PanelTester $panel, string $title = 'This week'): array
{
    $test->fakeAssistant(Reply::call('show-screen', ['title' => $title, 'description' => 'What we have.', 'parts' => [['type' => 'stats', 'stats' => [['label' => 'All', 'resource' => 'articles', 'aggregate' => 'count']]]]]), Reply::text('Shown.'));
    $chat = $panel->assistant();
    $chat->send('Show me')->assertToolCalled('show-screen');

    return [(string) $chat->conversation(), 'call-1-0'];
}

it('keeps a call\'s screen as the user\'s own, encrypted, and changes it for nobody else', function () {
    /** @var ScreenTestCase $this */
    $desk = new Desk;
    actingAs($desk->ada);
    $panel = $this->panel('aide', $desk->forge);
    [$conversation, $call] = showCount($this, $panel);
    $source = ['source' => ['conversationId' => $conversation, 'toolCallId' => $call]];
    $answer = postJson('/aide/forge/screens', $source)->assertStatus(302);
    $screen = savedAt($answer);

    expect($screen->title)->toBe('This week')->and($screen->shared)->toBeFalse()->and($screen->pinned)->toBeFalse();
    $row = (array) DB::table('halogen_screens')->sole();
    expect(json_encode($row, JSON_THROW_ON_ERROR))->not->toContain('This week', 'articles');
    $page = $panel->get("screens/{$screen->id}");
    expect($page->component)->toBe('Halogen/Screens/Show')
        ->and($page->prop('saved.isOwn'))->toBeTrue()
        ->and($page->prop('view.description'))->toBe('What we have.')
        ->and($page->prop('view.parts.0.dataUrl'))->toBe("/aide/forge/screens/{$screen->id}/0")
        ->and($page->prop('panel.assistant.screensUrl'))->toBe('/aide/forge/screens')
        ->and($page->prop('panel.assistant.canShareScreens'))->toBeTrue();
    getJson("/aide/forge/screens/{$screen->id}/0")->assertJsonPath('stats.stats.0.value', 1);

    patchJson("/aide/forge/screens/{$screen->id}", ['title' => '  Renamed ', 'pinned' => true])->assertStatus(303);
    expect($screen->refresh()->title)->toBe('Renamed')->and($screen->pinned)->toBeTrue();
    patchJson("/aide/forge/screens/{$screen->id}", ['title' => ' '])->assertUnprocessable()->assertJsonValidationErrors('title');
    patchJson("/aide/forge/screens/{$screen->id}", ['shared' => 'yes'])->assertUnprocessable()->assertJsonValidationErrors('shared');
    postJson('/aide/forge/screens', [...$source, 'copy' => $screen->id])->assertUnprocessable()->assertJsonValidationErrors(['source' => 'not both']);
    postJson('/aide/forge/screens', [])->assertUnprocessable()->assertJsonValidationErrors('source');

    enter(WireTestCase::editor('editor', $desk->forge));
    foreach ([get("/aide/forge/screens/{$screen->id}"), getJson("/aide/forge/screens/{$screen->id}/0"), patchJson("/aide/forge/screens/{$screen->id}", ['title' => 'Mine']), deleteJson("/aide/forge/screens/{$screen->id}"), postJson('/aide/forge/screens', ['copy' => $screen->id]), postJson('/aide/forge/screens', $source)] as $refused) {
        $refused->assertNotFound();
    }
    enter($desk->ada);
    get("/aide/anvil/screens/{$screen->id}")->assertNotFound();
    expect($this->panel('aide', $desk->anvil)->get('screens')->prop('screens'))->toBe([]);
    deleteJson("/aide/forge/screens/{$screen->id}")->assertStatus(303);
    expect(StoredScreen::query()->count())->toBe(0);
});

it('shows a shared screen to the team as each of them, and lets its owner alone change it', function () {
    /** @var ScreenTestCase $this */
    $desk = new Desk;
    actingAs($desk->ada);
    [$conversation, $call] = showCount($this, $this->panel('aide', $desk->forge), 'Beta');
    $screen = savedAt(postJson('/aide/forge/screens', ['source' => ['conversationId' => $conversation, 'toolCallId' => $call], 'title' => 'Beta']));
    patchJson("/aide/forge/screens/{$screen->id}", ['shared' => true, 'pinned' => true])->assertStatus(303);

    enter($reader = WireTestCase::editor('writer', $desk->forge));
    $panel = $this->panel('aide', $desk->forge);
    $page = $panel->get("screens/{$screen->id}");
    expect($page->prop('saved.isOwn'))->toBeNull()
        ->and($page->prop('saved.owner.name'))->toBe('Ada Lovelace')
        ->and($page->prop('saved.shared'))->toBeTrue()
        ->and(json_encode($page->props))->not->toContain($desk->ada->email)
        ->and($page->prop('panel.assistant.canShareScreens'))->toBeNull();
    patchJson("/aide/forge/screens/{$screen->id}", ['title' => 'Mine'])->assertForbidden();
    deleteJson("/aide/forge/screens/{$screen->id}")->assertForbidden();

    $copy = savedAt(postJson('/aide/forge/screens', ['copy' => $screen->id]));
    expect($copy->only(['title', 'shared', 'pinned']))->toBe(['title' => 'Beta', 'shared' => false, 'pinned' => false]);
    patchJson("/aide/forge/screens/{$copy->id}", ['shared' => true])->assertForbidden();
    patchJson("/aide/forge/screens/{$copy->id}", ['title' => 'Alpha', 'pinned' => true])->assertStatus(303);
    $list = $panel->get('screens');
    expect(array_column((array) $list->prop('screens'), 'title'))->toBe(['Alpha', 'Beta']);
    $group = Arr::last((array) $list->prop('panel.navigation'));
    expect(data_get($group, 'label'))->toBe('Assistant')
        ->and(data_get($group, 'items.0.url'))->toBe('/aide/forge/screens')
        ->and(array_column((array) data_get($group, 'items.0.children'), 'label'))->toBe(['Alpha', 'Beta']);

    // A screen whose owner may share no longer: they withdraw it, and change nothing that the team sees.
    enter($desk->ada);
    $desk->ada->forceFill(['role' => 'writer'])->save();
    patchJson("/aide/forge/screens/{$screen->id}", ['title' => 'Gamma'])->assertForbidden();
    patchJson("/aide/forge/screens/{$screen->id}", ['title' => 'Gamma', 'shared' => false])->assertStatus(303);
    enter($reader);
    get("/aide/forge/screens/{$screen->id}")->assertNotFound();
});

it('opens no screen to who acts as another user', function () {
    /** @var ScreenTestCase $this */
    $desk = new Desk;
    actingAs($desk->ada);
    expect($this->panel('aide', $desk->forge)->get('screens')->component)->toBe('Halogen/Screens/Index');
    $access = app(AssistantAccess::class);
    $request = Request::create('/aide/forge');
    $request->setLaravelSession($session = app(Store::class));
    expect($access->opensScreens($request))->toBeTrue();
    $session->put('halogen.impersonation.web', ['panel' => 'aide', 'user' => (string) $desk->ada->id, 'by' => '9', 'password' => '', 'passed' => true]);
    expect($access->opensScreens($request))->toBeFalse();
});
