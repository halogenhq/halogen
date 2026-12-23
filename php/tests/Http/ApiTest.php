<?php

declare(strict_types=1);

use Halogen\Ai\AccessToken;
use Halogen\Ai\AccessTokens;
use Halogen\Ai\Grant;
use Halogen\Events\AuthorizationDenied;
use Halogen\Schema\AiScope;
use Halogen\Tests\Fixtures\Archive\Paper;
use Halogen\Tests\Fixtures\Models\Comment;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\Fixtures\Newsroom\Article;
use Halogen\Tests\Fixtures\Newsroom\Issue;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Halogen\Tests\Fixtures\Newsroom\Series;
use Halogen\Tests\Fixtures\Newsroom\Tag;
use Halogen\Tests\Fixtures\Wire\Desk;
use Halogen\Tests\WireTestCase;
use Illuminate\Support\Facades\Event;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\call;
use function Pest\Laravel\flushSession;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\travel;

uses(WireTestCase::class);

it('answers only a token of the panel that still stands', function () {
    $desk = new Desk;
    $token = WireTestCase::token($desk->ada);
    $path = '/wire/forge/api/articles';

    WireTestCase::wire($token, 'GET', $path)->assertOk()->assertJsonPath('data.*.title', ['Borrowing']);
    getJson($path)->assertUnauthorized()->assertHeader('Content-Type', 'application/problem+json')->assertHeader('WWW-Authenticate');
    WireTestCase::wire(WireTestCase::token($desk->ada, 'feed'), 'GET', $path)->assertUnauthorized();
    WireTestCase::wire(substr($token, 0, -1).'!', 'GET', $path)->assertUnauthorized();
    actingAs($desk->ada)->getJson($path)->assertUnauthorized();
});

it('asks for the expiry and the revocation on every request', function () {
    $desk = new Desk;
    $tokens = app(AccessTokens::class);
    $created = $tokens->create('wire', $desk->ada, 'A day', Grant::make(AiScope::Read), now()->addDay());
    $path = '/wire/forge/api/articles';
    WireTestCase::wire($created->plainText, 'GET', $path)->assertOk();

    travel(2)->days();
    WireTestCase::wire($created->plainText, 'GET', $path)->assertUnauthorized();

    $second = $tokens->create('wire', $desk->ada, 'Another', Grant::make(AiScope::Read));
    WireTestCase::wire($second->plainText, 'GET', $path)->assertOk();
    expect($tokens->revoke('wire', WireTestCase::editor('editor', $desk->forge), $second->token->id))->toBeFalse();
    expect($tokens->revoke('wire', $desk->ada, $second->token->id))->toBeTrue();
    WireTestCase::wire($second->plainText, 'GET', $path)->assertUnauthorized();
});

it('keeps no token that reads from the database', function () {
    $desk = new Desk;
    $token = WireTestCase::token($desk->ada);

    expect(json_encode(AccessToken::query()->sole()->getAttributes()))->not->toContain(substr($token, 40, 20));
});

it('stops at once for a user who loses the panel', function () {
    $desk = new Desk;
    $token = WireTestCase::token($desk->ada);
    $desk->ada->update(['role' => 'reader']);

    WireTestCase::wire($token, 'GET', '/wire/forge/api/articles')->assertForbidden();
});

it('opens only what a resource and its scopes open', function () {
    $desk = new Desk;
    $token = WireTestCase::token($desk->ada);
    WireTestCase::wire($token, 'GET', '/wire/forge/api/tags')->assertNotFound()->assertJsonMissingPath('detail');
    WireTestCase::wire($token, 'POST', '/wire/forge/api/issues', ['title' => 'August'])->assertStatus(405)->assertHeader('Allow');
    WireTestCase::wire($token, 'DELETE', "/wire/forge/api/issues/{$desk->issue->id}")->assertStatus(405);

    $reader = WireTestCase::token($desk->ada, grant: Grant::make(AiScope::Read));
    WireTestCase::wire($reader, 'DELETE', "/wire/forge/api/articles/{$desk->article->id}")->assertForbidden()
        ->assertHeader('WWW-Authenticate', 'Bearer error="insufficient_scope", scope="delete", resource_metadata="http://localhost/.well-known/oauth-protected-resource/wire/forge/api"');
    $narrow = WireTestCase::token($desk->ada, grant: Grant::make(AiScope::Read)->only(['issues']));
    WireTestCase::wire($narrow, 'GET', '/wire/forge/api/issues')->assertOk();
    WireTestCase::wire($narrow, 'GET', '/wire/forge/api/articles')->assertForbidden();
    expect(Article::query()->count())->toBe(2);
});

it('asks the policy whatever the scopes', function () {
    $desk = new Desk;
    Event::fake([AuthorizationDenied::class]);
    $desk->ada->update(['role' => 'proofreader']);
    $token = WireTestCase::token($desk->ada);

    WireTestCase::wire($token, 'GET', '/wire/forge/api/articles')->assertOk();
    WireTestCase::wire($token, 'PATCH', "/wire/forge/api/articles/{$desk->article->id}", ['title' => 'Owning'])
        ->assertForbidden()->assertJsonPath('detail', 'Proofreaders change nothing.');
    WireTestCase::wire($token, 'DELETE', "/wire/forge/api/articles/{$desk->article->id}")->assertForbidden();
    WireTestCase::wire($token, 'POST', '/wire/forge/api/articles/actions/move', ['selection' => ['keys' => [(string) $desk->article->id]]])->assertForbidden();
    expect($desk->article->refresh()->title)->toBe('Borrowing');
    Event::assertDispatchedTimes(AuthorizationDenied::class, 3);
});

it("tells nothing of another tenant's records", function () {
    $desk = new Desk;
    $token = WireTestCase::token($desk->ada);
    $path = '/wire/forge/api/articles';
    $missing = WireTestCase::wire($token, 'GET', "{$path}/999")->assertNotFound()->json();

    foreach (['GET', 'PATCH', 'DELETE'] as $method) {
        expect(WireTestCase::wire($token, $method, "{$path}/{$desk->foreign->id}")->assertNotFound()->json())->toBe($missing);
    }
    WireTestCase::wire($token, 'POST', $path, ['title' => 'Stolen', 'issue_id' => $desk->other->id, 'author_id' => $desk->ada->id])
        ->assertUnprocessable()->assertJsonPath('errors.0.pointer', '/issue_id');
    WireTestCase::wire($token, 'POST', "{$path}/actions/move-selected", ['selection' => ['keys' => [(string) $desk->foreign->id]], 'input' => ['number' => $desk->issue->id]]);
    expect($desk->foreign->refresh()->issue_id)->toBe($desk->other->id);

    $stranger = WireTestCase::token(WireTestCase::editor('editor', $desk->anvil));
    $none = WireTestCase::wire($stranger, 'GET', '/wire/nowhere/api/articles')->assertNotFound()->json();
    expect(WireTestCase::wire($stranger, 'GET', $path)->assertNotFound()->json())->toBe($none);
});

it('leaves a token in the tenants that it names', function () {
    $desk = new Desk;
    $token = WireTestCase::token($desk->ada, grant: Grant::make(AiScope::Read)->onlyTenants([$desk->forge]));

    WireTestCase::wire($token, 'GET', '/wire/forge/api/articles')->assertOk();
    WireTestCase::wire($token, 'GET', '/wire/anvil/api/articles')->assertNotFound();
});

it("validates a write with the form's rules and answers what the token may read", function () {
    $desk = new Desk;
    $path = '/wire/forge/api/articles';
    $values = ['title' => 'Lifetimes', 'issue_id' => $desk->issue->id, 'author_id' => $desk->ada->id];
    $token = WireTestCase::token($desk->ada);

    WireTestCase::wire($token, 'POST', $path, ['title' => 'Borrowing', 'featured' => true] + $values)->assertUnprocessable()->assertJsonPath('errors.*.pointer', ['/featured']);
    WireTestCase::wire($token, 'POST', $path, ['title' => 'Borrowing'] + $values)->assertUnprocessable()->assertJsonPath('errors.*.pointer', ['/title']);
    $created = WireTestCase::wire($token, 'POST', $path, $values)->assertCreated()->assertJsonPath('title', 'Lifetimes');
    WireTestCase::wire($token, 'GET', (string) $created->headers->get('Location'))->assertOk()->assertJsonPath('title', 'Lifetimes');

    $writer = WireTestCase::token($desk->ada, grant: Grant::make(AiScope::Write));
    $written = WireTestCase::wire($writer, 'PATCH', "{$path}/{$desk->article->id}", ['title' => 'Owning'], ['If-Match' => '*'])->assertNoContent();
    expect($written->getContent())->toBe('')->and($desk->article->refresh()->title)->toBe('Owning');
    WireTestCase::wire($token, 'DELETE', "{$path}/{$desk->article->id}")->assertStatus(428);
    WireTestCase::wire($token, 'DELETE', "{$path}/{$desk->article->id}", headers: ['If-Match' => '*'])->assertNoContent();
    expect(Article::query()->whereKey($desk->article->id)->exists())->toBeFalse();
});

it('writes over the version that the client read alone', function () {
    $desk = new Desk;
    $token = WireTestCase::token($desk->ada);
    $path = "/wire/forge/api/issues/{$desk->issue->id}";
    $read = WireTestCase::wire($token, 'GET', $path)->assertOk();
    $tag = (string) $read->headers->get('ETag');

    expect($tag)->not->toBe('');
    WireTestCase::wire($token, 'GET', $path, headers: ['If-None-Match' => $tag])->assertStatus(304);
    WireTestCase::wire($token, 'PATCH', $path, ['title' => 'Junho'])->assertStatus(428);
    WireTestCase::wire($token, 'PATCH', $path, ['title' => 'Junho'], ['If-Match' => $tag])->assertOk()->assertJsonPath('title', 'Junho');
    WireTestCase::wire($token, 'PATCH', $path, ['title' => 'Juin'], ['If-Match' => $tag])->assertStatus(412)->assertJsonPath('record.title', 'Junho');
    expect($desk->issue->refresh()->title)->toBe('Junho');
});

it('hides a field from whom the form hides it', function () {
    $desk = new Desk;
    $token = WireTestCase::token($desk->ada);
    $path = "/wire/forge/api/issues/{$desk->issue->id}";
    $read = WireTestCase::wire($token, 'GET', $path)->assertOk()->assertJsonMissingPath('note');

    WireTestCase::wire($token, 'PATCH', $path, ['note' => 'mine'], ['If-Match' => (string) $read->headers->get('ETag')])
        ->assertUnprocessable()->assertJsonPath('errors.*.pointer', ['/note']);
    $desk->ada->update(['role' => 'chief']);
    WireTestCase::wire($token, 'GET', $path)->assertJsonPath('note', 'late');
});

it('runs an action on what the token sees', function () {
    $desk = new Desk;
    $token = WireTestCase::token($desk->ada);
    $august = Issue::query()->create(['publication_id' => $desk->forge->id, 'title' => 'August']);
    $path = '/wire/forge/api/articles/actions';

    WireTestCase::wire($token, 'POST', "{$path}/move", ['selection' => ['keys' => [(string) $desk->article->id]], 'input' => ['number' => $august->id]])
        ->assertOk()->assertJsonPath('records.0.outcome', 'succeeded');
    expect($desk->article->refresh()->issue_id)->toBe($august->id);
    WireTestCase::wire($token, 'POST', "{$path}/move", ['selection' => ['keys' => [(string) $desk->foreign->id]], 'input' => ['number' => $august->id]])->assertNotFound();
    WireTestCase::wire($token, 'POST', "{$path}/move", ['selection' => ['keys' => [(string) $desk->article->id]], 'input' => ['issue_id' => $desk->other->id]])
        ->assertUnprocessable()->assertJsonPath('errors.0.pointer', '/input/issue_id');
    WireTestCase::wire($token, 'POST', "{$path}/move-selected", ['selection' => ['all' => true, 'search' => 'Borrow'], 'input' => ['number' => $desk->issue->id]])->assertOk();
    expect($desk->article->refresh()->issue_id)->toBe($desk->issue->id);
    WireTestCase::wire($token, 'POST', "{$path}/replicate", [])->assertNotFound();
});

it("runs a page's action that the API opens", function () {
    $desk = new Desk;
    $path = '/wire/forge/api/actions/clear-reports';
    $token = WireTestCase::token($desk->ada);

    WireTestCase::wire($token, 'POST', $path)->assertForbidden();
    $desk->ada->update(['role' => 'admin']);
    WireTestCase::wire($token, 'POST', $path)->assertOk();
    WireTestCase::wire($token, 'POST', $path, ['selection' => ['keys' => ['1']]])->assertUnprocessable()->assertJsonPath('errors.*.pointer', ['/selection']);
    WireTestCase::wire($token, 'POST', '/wire/forge/api/actions/purge-cache')->assertNotFound();
    WireTestCase::wire(WireTestCase::token($desk->ada, grant: Grant::make(AiScope::Read)), 'POST', $path)->assertForbidden();
});

it('links and unlinks the records of an open relation', function () {
    $desk = new Desk;
    $series = Series::query()->create(['publication_id' => $desk->forge->id, 'title' => 'Rust', 'beat' => 'local']);
    [$own, $foreign] = array_map(fn (Publication $of): Tag => Tag::query()->forceCreate(['publication_id' => $of->id, 'name' => "of {$of->slug}"]), [$desk->forge, $desk->anvil]);
    $token = WireTestCase::token($desk->ada);
    $path = "/wire/forge/api/series/{$series->id}";

    WireTestCase::wire($token, 'GET', $path)->assertOk()->assertJsonMissingPath('beat')->assertJsonPath('title', 'Rust');
    WireTestCase::wire($token, 'POST', "{$path}/relationships/tags", ['keys' => [(string) $own->id]])->assertUnprocessable()->assertJsonPath('errors.*.pointer', ['/input/source']);
    WireTestCase::wire($token, 'POST', "{$path}/relationships/tags", ['keys' => [(string) $foreign->id], 'input' => ['source' => 'script']])
        ->assertUnprocessable()->assertJsonPath('errors.0.pointer', fn (string $at): bool => str_starts_with($at, '/keys'));
    WireTestCase::wire($token, 'POST', "{$path}/relationships/tags", ['keys' => [(string) $own->id], 'input' => ['source' => 'script']])->assertNoContent();
    expect($series->tags()->pluck('tags.id')->all())->toBe([$own->id]);
    WireTestCase::wire($token, 'DELETE', "{$path}/relationships/tags", ['keys' => [(string) $own->id]])->assertOk()->assertJsonPath('records.0.outcome', 'succeeded');
    expect($series->tags()->count())->toBe(0);
    WireTestCase::wire($token, 'POST', "{$path}/relationships/editors", ['keys' => ['1']])->assertNotFound();

    $reader = WireTestCase::token($desk->ada, grant: Grant::make(AiScope::Read));
    WireTestCase::wire($reader, 'POST', "{$path}/relationships/tags", ['keys' => [(string) $own->id], 'input' => ['source' => 'script']])->assertForbidden();
});

it("limits a user's calls across their tokens", function () {
    $desk = new Desk;
    [$first, $second] = [WireTestCase::token($desk->ada), WireTestCase::token($desk->ada)];
    $other = WireTestCase::token(WireTestCase::editor('editor', $desk->forge));
    foreach (range(1, 10) as $_) {
        WireTestCase::wire($first, 'GET', '/wire/forge/api/articles')->assertOk();
        WireTestCase::wire($second, 'GET', '/wire/forge/api/articles')->assertOk();
    }

    WireTestCase::wire($second, 'GET', '/wire/forge/api/articles')->assertStatus(429)->assertHeader('Retry-After')->assertHeader('Content-Type', 'application/problem+json');
    WireTestCase::wire($other, 'GET', '/wire/forge/api/articles')->assertOk();
});

it('limits the writes below the reads', function () {
    $desk = new Desk;
    $token = WireTestCase::token($desk->ada);
    foreach (range(1, 6) as $_) {
        WireTestCase::wire($token, 'POST', '/wire/forge/api/articles')->assertUnprocessable();
    }

    WireTestCase::wire($token, 'POST', '/wire/forge/api/articles')->assertStatus(429);
    WireTestCase::wire($token, 'GET', '/wire/forge/api/articles')->assertOk();
});

it('leaves a password, a file that isn\'t public and a withheld field out', function () {
    $desk = new Desk;
    $post = Post::query()->forceCreate(['author_id' => $desk->ada->id, 'title' => 'Fees', 'fee' => 90]);
    $theirs = Post::query()->forceCreate(['author_id' => WireTestCase::editor()->id, 'title' => 'Theirs', 'fee' => 70]);
    $paper = Paper::query()->create(['title' => 'Deed', 'cover' => 'covers/deed.png', 'scans' => ['scans/deed.pdf'], 'poster' => 'posters/deed.png']);
    $token = WireTestCase::token($desk->ada, 'feed');

    WireTestCase::wire($token, 'GET', "/feed/api/posts/{$post->id}")->assertOk()->assertJsonMissingPath('status')->assertJsonPath('fee', '90.00');
    WireTestCase::wire($token, 'GET', "/feed/api/posts/{$theirs->id}")->assertOk()->assertJsonMissingPath('fee');
    WireTestCase::wire($token, 'GET', '/feed/api/posts')->assertOk()->assertJsonMissingPath('data.0.status')->assertJsonMissingPath('data.0.fee');
    WireTestCase::wire($token, 'GET', '/feed/api/posts?sort=status')->assertUnprocessable();
    WireTestCase::wire($token, 'PATCH', "/feed/api/posts/{$post->id}", ['status' => 'published'], ['If-Match' => '*'])->assertUnprocessable()->assertJsonPath('errors.*.pointer', ['/status']);
    $desk->ada->update(['role' => 'admin']);
    WireTestCase::wire($token, 'GET', "/feed/api/users/{$desk->ada->id}")->assertOk()->assertJsonPath('email', $desk->ada->email)->assertJsonMissingPath('password');
    foreach (["/feed/api/papers/{$paper->id}", '/feed/api/papers'] as $path) {
        $read = WireTestCase::wire($token, 'GET', $path)->assertOk()->assertSee('Deed');
        $read->assertDontSee('covers')->assertDontSee('scans\/', false);
    }
    $desk->ada->update(['role' => 'editor']);
    $paper->update(['secret' => true]);
    WireTestCase::wire($token, 'GET', "/feed/api/papers/{$paper->id}")->assertForbidden();
});

it('serves a panel without pages', function () {
    $desk = new Desk;
    $token = WireTestCase::token($desk->ada, 'feed');

    get('/feed')->assertNotFound();
    get('/feed/login')->assertNotFound();
    get('/feed/posts')->assertNotFound();
    WireTestCase::wire($token, 'GET', '/feed/api/posts')->assertOk();
});

it("writes a resource without pages through the host's own classes", function () {
    $desk = new Desk;
    $post = Post::query()->forceCreate(['author_id' => $desk->ada->id, 'title' => 'Open']);
    $token = WireTestCase::token($desk->ada, 'feed');
    $path = '/feed/api/comments';

    $created = WireTestCase::wire($token, 'POST', $path, ['post_id' => $post->id, 'body' => 'First'])->assertCreated()->assertExactJson(['post_id' => $post->id, 'said' => 'First'])->assertHeaderMissing('ETag');
    WireTestCase::wire($token, 'POST', $path, ['post_id' => 'one', 'body' => 'First'])->assertUnprocessable()->assertJsonPath('errors.*.pointer', ['/post_id']);
    WireTestCase::wire($token, 'POST', $path, ['post_id' => 999, 'body' => str_repeat('a', 41)])->assertUnprocessable()->assertJsonPath('errors.*.pointer', ['/post_id', '/body']);
    $at = (string) $created->headers->get('Location');
    WireTestCase::wire($token, 'PATCH', $at, ['body' => 'Second'])->assertUnprocessable();
    WireTestCase::wire($token, 'PATCH', $at, ['post_id' => $post->id, 'body' => 'Second'])->assertOk()->assertJsonPath('said', 'Second');
    WireTestCase::wire($token, 'GET', $path)->assertOk()->assertJsonPath('data', [['post_id' => $post->id, 'said' => 'Second']]);
    $desk->ada->update(['role' => 'proofreader']);
    WireTestCase::wire($token, 'DELETE', $at)->assertForbidden();
    $desk->ada->update(['role' => 'editor']);
    WireTestCase::wire($token, 'DELETE', $at)->assertNoContent();
    expect(Comment::query()->count())->toBe(0);
});

it('refuses a body that is no JSON object of a fair size', function () {
    $desk = new Desk;
    $token = WireTestCase::token($desk->ada);
    $send = fn (string $body) => call('POST', '/wire/forge/api/articles', server: ['HTTP_AUTHORIZATION' => "Bearer {$token}", 'CONTENT_TYPE' => 'application/json'], content: $body);

    $send('[1]')->assertBadRequest()->assertHeader('Content-Type', 'application/problem+json');
    $send('{"title":')->assertBadRequest();
    $send('{"title":"'.str_repeat('a', 2 ** 22).'"}')->assertStatus(413);
});

it('issues a token from the panel to a user who confirmed their password', function () {
    $desk = new Desk;
    $offer = ['name' => 'Report', 'scopes' => ['read'], 'expiresInDays' => 30];
    $path = '/wire/forge/access-tokens';
    actingAs($desk->ada)->postJson($path, $offer)->assertStatus(423);
    actingAs($desk->ada)->postJson('/wire/confirm-password', ['password' => 'secret-password'])->assertRedirect();

    actingAs($desk->ada)->postJson($path, [...$offer, 'expiresInDays' => 91])->assertUnprocessable()->assertJsonValidationErrors('expiresInDays');
    actingAs($desk->ada)->postJson($path, [...$offer, 'scopes' => ['everything']])->assertUnprocessable();
    $created = actingAs($desk->ada)->postJson($path, $offer)->assertOk()->assertJsonPath('token.name', 'Report');
    /** @var array{plainText: string, token: array{id: string}} $issued */
    $issued = $created->json();
    WireTestCase::wire($issued['plainText'], 'GET', '/wire/forge/api/articles')->assertOk();

    $id = $issued['token']['id'];
    $other = WireTestCase::editor('editor', $desk->forge);
    flushSession();
    actingAs($other)->deleteJson("{$path}/{$id}")->assertNotFound();
    flushSession();
    actingAs($desk->ada)->deleteJson("{$path}/{$id}")->assertRedirect();
    expect(AccessToken::query()->count())->toBe(0);
});
