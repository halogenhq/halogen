<?php

declare(strict_types=1);

use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Ai\AccessToken;
use Halogen\Ai\AccessTokens;
use Halogen\Ai\Grant;
use Halogen\Api\ApiAccess;
use Halogen\Authorization\PolicyAbility;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\SparklineEntry;
use Halogen\Entries\TextEntry;
use Halogen\Events\AuthorizationDenied;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Http\Answers;
use Halogen\Panels;
use Halogen\Schema\AiScope;
use Halogen\Table\QueryFilter;
use Halogen\Table\SelectFilter;
use Halogen\Table\SparklineColumn;
use Halogen\Table\Tab;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Tests\Fixtures\Archive\Binder;
use Halogen\Tests\Fixtures\Archive\Paper;
use Halogen\Tests\Fixtures\Models\Comment;
use Halogen\Tests\Fixtures\Models\Post;
use Halogen\Tests\Fixtures\Newsroom\Article;
use Halogen\Tests\Fixtures\Newsroom\ArticleResource;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Halogen\Tests\Fixtures\Newsroom\Issue;
use Halogen\Tests\Fixtures\Newsroom\IssueResource;
use Halogen\Tests\Fixtures\Newsroom\MoveSelected;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Halogen\Tests\Fixtures\Newsroom\Series;
use Halogen\Tests\Fixtures\Newsroom\Tag;
use Halogen\Tests\Fixtures\Wire\CommentLine;
use Halogen\Tests\Fixtures\Wire\CountArticles;
use Halogen\Tests\Fixtures\Wire\Desk;
use Halogen\Tests\Fixtures\Wire\WiredArticleResource;
use Halogen\Tests\Fixtures\Wire\WiredIssueResource;
use Halogen\Tests\WireTestCase;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Storage;
use Illuminate\Testing\TestResponse;

use function Halogen\Form\field;
use function Pest\Laravel\actingAs;
use function Pest\Laravel\call;
use function Pest\Laravel\flushSession;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\postJson;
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

it('asks what answers before the policies', function () {
    $desk = new Desk;
    $token = WireTestCase::token($desk->ada);
    app(Panels::class)->get('wire')->extensions->authorizers = [fn (Authenticatable $user, PolicyAbility $ability): ?bool => $ability->name === 'DeskPolicy::view_any' ? false : null];

    WireTestCase::wire($token, 'GET', '/wire/forge/api/articles')->assertForbidden();
});

it('opens only what a resource and its scopes open', function () {
    $desk = new Desk;
    $token = WireTestCase::token($desk->ada);
    WireTestCase::wire($token, 'GET', '/wire/forge/api/tags')->assertNotFound()->assertJsonMissingPath('detail');
    WireTestCase::wire($token, 'POST', '/wire/forge/api/issues', ['title' => 'August'])->assertNotFound();
    WireTestCase::wire($token, 'DELETE', "/wire/forge/api/issues/{$desk->issue->id}")->assertNotFound();
    WireTestCase::wire($token, 'PUT', "/wire/forge/api/issues/{$desk->issue->id}")->assertStatus(405)->assertHeader('Allow', 'GET, HEAD, PATCH, DELETE');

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

it('keeps the choice that the record holds though its option is disabled', function () {
    $desk = new Desk;
    app()->instance(WiredArticleResource::class, new class extends ArticleResource
    {
        public function form(Columns $article): Form
        {
            return Form::make([
                TextInput::make($article->title)->required(),
                Select::make($article->section)->options(['news' => 'News', 'culture' => 'Culture', 'obituaries' => 'Obituaries'])->disabledOptions('culture', 'obituaries'),
            ]);
        }

        public function api(Columns $article): ApiAccess
        {
            return ApiAccess::read()->update();
        }
    });
    $desk->article->forceFill(['section' => 'culture'])->save();
    $write = fn (string $section): TestResponse => WireTestCase::wire(WireTestCase::token($desk->ada), 'PATCH', "/wire/forge/api/articles/{$desk->article->id}", ['title' => 'Owning', 'section' => $section], ['If-Match' => '*']);

    $write('culture')->assertOk()->assertJsonPath('section', 'culture')->assertJsonPath('title', 'Owning');
    $write('obituaries')->assertUnprocessable()->assertJsonPath('errors.*.pointer', ['/section']);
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
    $path = '/wire/forge/api/articles/actions';
    $august = Issue::query()->create(['publication_id' => $desk->forge->id, 'title' => 'August']);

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
    WireTestCase::wire($token, 'POST', $path, ['selection' => ['keys' => ['1']]])->assertOk();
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

it('lets a network make as many calls as the panel gives a user', function () {
    $post = fn () => postJson('/feed/mcp', ['jsonrpc' => '2.0', 'id' => 1, 'method' => 'tools/list']);
    getJson('/feed/api/posts')->assertUnauthorized()->assertHeader('X-RateLimit-Limit', '600');
    $post()->assertUnauthorized()->assertHeader('X-RateLimit-Limit', '600');

    app(Panels::class)->get('feed')->programs->api?->rateLimit(1_000);

    getJson('/feed/api/posts')->assertUnauthorized()->assertHeader('X-RateLimit-Limit', '1000');
    $post()->assertUnauthorized()->assertHeader('X-RateLimit-Limit', '1000');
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

it('leaves a password, the path of a file and a withheld field out', function () {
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
        WireTestCase::wire($token, 'GET', $path)->assertOk()->assertSee('Deed')->assertDontSee('covers')->assertDontSee('scans\/', false);
    }
    $desk->ada->update(['role' => 'editor']);
    $paper->update(['secret' => true]);
    WireTestCase::wire($token, 'GET', "/feed/api/papers/{$paper->id}")->assertForbidden();
});

it('downloads a file of a record by its field', function () {
    $desk = new Desk;
    Storage::disk('local')->put('covers/a.png', 'cover');
    Storage::disk('local')->put('scans/b.pdf', 'second');
    $paper = Paper::query()->create(['title' => 'Deed', 'cover' => 'covers/a.png', 'cover_name' => "Lan's deed.png", 'scans' => ['scans/lost.pdf', 'scans/b.pdf'], 'scan_names' => ['scans/b.pdf' => 'Page 2.pdf']]);
    $token = WireTestCase::token($desk->ada, 'feed');
    $read = fn (string $place): TestResponse => WireTestCase::wire($token, 'GET', "/feed/api/papers/{$paper->id}/files/{$place}");

    $cover = $read('cover')->assertOk()->assertHeader('Content-Disposition', "attachment; filename*=UTF-8''Lan%27s%20deed.png")->assertHeader('X-Content-Type-Options', 'nosniff');
    expect($cover->baseResponse->headers->get('Cache-Control'))->toContain('private')->toContain('no-cache')
        ->and($cover->streamedContent())->toBe('cover');
    $read('scans.1')->assertOk()->assertHeader('Content-Disposition', "attachment; filename*=UTF-8''Page%202.pdf");
    foreach (['scans', 'scans.0', 'scans.2', 'cover.0', 'title', 'poster', 'receipt', 'covers%2Fa.png'] as $none) {
        $read($none)->assertNotFound()->assertHeader('Content-Type', 'application/problem+json');
    }
    WireTestCase::wire($token, 'POST', "/feed/api/papers/{$paper->id}/files/cover")->assertMethodNotAllowed()->assertHeader('Allow', 'GET, HEAD');
    getJson("/feed/api/papers/{$paper->id}/files/cover")->assertUnauthorized();
    expect(WireTestCase::wire($token, 'GET', '/feed/api/openapi.json')->json('paths./papers/{key}/files/{file}.get.parameters.1.description'))->toContain('`cover`, `poster`, `scans`');

    $paper->update(['cover' => '../secrets.env']);
    $read('cover')->assertNotFound();
    $paper->update(['secret' => true]);
    $read('scans.1')->assertForbidden();
    $paper->forceDelete();
    $read('scans.1')->assertNotFound();
});

it('gives the address of each file, in a list for a record that the user may view', function () {
    $desk = new Desk;
    $files = ['cover' => 'covers/a.png', 'scans' => ['scans/lost.pdf', 'scans/b.pdf']];
    $paper = Paper::query()->create(['title' => 'Deed', ...$files, 'poster' => 'posters/a.png']);
    Paper::query()->create(['title' => 'Will', ...$files, 'secret' => true]);
    $token = WireTestCase::token($desk->ada, 'feed');
    $base = "http://localhost/feed/api/papers/{$paper->id}/files";
    $shown = ['cover' => "{$base}/cover", 'scans' => ["{$base}/scans.0", "{$base}/scans.1"]];

    expect(WireTestCase::wire($token, 'GET', "/feed/api/papers/{$paper->id}")->assertOk()->json())->toMatchArray([...$shown, 'poster' => Storage::disk('public')->url('posters/a.png')]);
    $rows = WireTestCase::wire($token, 'GET', '/feed/api/papers')->assertOk()->collect('data')->keyBy('title');
    expect($rows['Deed'])->toMatchArray($shown)->and($rows['Will'])->toMatchArray(['cover' => null, 'scans' => null]);
    WireTestCase::wire($token, 'GET', '/feed/api/papers?lens=shelf')->assertOk()->assertJsonPath('data.*.cover', ["{$base}/cover", null]);
    tool($token, 'list-records', ['resource' => 'papers'], path: '/feed/mcp')->assertOk()->assertDontSee('covers')->assertDontSee('files');
});

it('downloads the files that the entries show their reader', function () {
    $desk = new Desk;
    foreach (['outer', 'open', 'sealed'] as $label) {
        Storage::disk('local')->put("labels/{$label}.png", $label);
    }
    $binder = Binder::query()->create(['name' => 'Outer', 'label' => 'labels/outer.png']);
    $binder->inner()->create(['name' => 'Open', 'label' => 'labels/open.png']);
    $binder->inner()->create(['name' => 'Sealed', 'label' => 'labels/sealed.png', 'secret' => true]);
    $token = WireTestCase::token($desk->ada, 'feed');
    $read = fn (string $place): TestResponse => WireTestCase::wire($token, 'GET', "/feed/api/binders/{$binder->id}/files/{$place}");

    expect(WireTestCase::wire($token, 'GET', "/feed/api/binders/{$binder->id}")->assertOk()->json('inner'))->toBe([
        ['name' => 'Open', 'label' => "http://localhost/feed/api/binders/{$binder->id}/files/inner.0.label"],
        ['name' => 'Sealed', 'label' => null],
    ]);
    expect($read('inner.0.label')->assertOk()->streamedContent())->toBe('open');
    // The record keeps its label from an editor, whom the list shows it to.
    expect(WireTestCase::wire($token, 'GET', "/feed/api/binders/{$binder->id}")->json())->not->toHaveKey('label')
        ->and(WireTestCase::wire($token, 'GET', '/feed/api/binders')->json('data.0.label'))->toEndWith('/files/label')
        ->and($read('label')->assertOk()->streamedContent())->toBe('outer');
    // The sealed binder is one that its own policy keeps from an editor.
    foreach (['inner.1.label', 'inner.2.label', 'inner.0', 'inner.0.name', 'inner.label', 'label.0'] as $none) {
        $read($none)->assertNotFound();
    }
    $desk->ada->update(['role' => 'admin']);
    expect(WireTestCase::wire($token, 'GET', "/feed/api/binders/{$binder->id}")->json('label.0.downloadUrl'))->toEndWith('/files/label')
        ->and($read('label')->assertOk()->streamedContent())->toBe('outer')
        ->and($read('inner.1.label')->assertOk()->streamedContent())->toBe('sealed');
});

it('serves a panel without pages', function () {
    $desk = new Desk;
    $token = WireTestCase::token($desk->ada, 'feed');

    get('/feed')->assertNotFound();
    get('/feed/login')->assertNotFound();
    get('/feed/posts')->assertNotFound();
    WireTestCase::wire($token, 'GET', '/feed/api/posts')->assertOk();
});

it("opens a plugin's resource under the scopes and the policies of the panel's own", function () {
    $desk = new Desk;
    $reads = WireTestCase::token($desk->ada, 'feed');

    WireTestCase::wire($reads, 'GET', '/feed/api/links-readers')->assertOk()->assertJsonFragment(['name' => 'Ada Lovelace']);
    WireTestCase::wire($reads, 'POST', '/feed/api/links-readers', ['name' => 'Ink'])->assertNotFound();
    WireTestCase::wire(WireTestCase::token($desk->ada, 'feed', Grant::make(AiScope::Read)->only(['posts'])), 'GET', '/feed/api/links-readers')->assertForbidden();
    expect(getJson('/feed/api/links-readers')->status())->toBe(401);
    Gate::before(fn (Editor $user, string $ability): ?bool => $ability === 'viewAny' ? false : null);
    WireTestCase::wire($reads, 'GET', '/feed/api/links-readers')->assertForbidden();
});

it('asks the policies again for each call, user and tenant', function () {
    $desk = new Desk;
    $asked = [];
    Gate::before(function (Editor $user, string $ability) use ($desk, &$asked): ?bool {
        if ($ability !== 'viewAny') {
            return null;
        }
        $asked[] = "{$user->id} in ".(app(CurrentTenant::class)->get()?->is($desk->forge) === true ? 'forge' : 'another');

        return $user->is($desk->ada) && app(CurrentTenant::class)->get()?->is($desk->forge) === true;
    });
    $desk->ada->publications()->syncWithoutDetaching([$desk->anvil->id]);
    $other = WireTestCase::editor('editor', $desk->forge);
    [$ada, $second, $theirs] = [WireTestCase::token($desk->ada), WireTestCase::token($desk->ada), WireTestCase::token($other)];

    WireTestCase::wire($ada, 'GET', '/wire/forge/api/articles')->assertOk();
    WireTestCase::wire($theirs, 'GET', '/wire/forge/api/articles')->assertForbidden();
    WireTestCase::wire($second, 'GET', '/wire/anvil/api/articles')->assertForbidden();
    WireTestCase::wire($second, 'GET', '/wire/forge/api/articles')->assertOk();
    expect(array_values(array_unique($asked)))->toBe(["{$desk->ada->id} in forge", "{$other->id} in forge", "{$desk->ada->id} in another"]);

    Gate::before(fn (Editor $user, string $ability): ?bool => $ability === 'open-admin' ? false : null);
    WireTestCase::wire($ada, 'GET', '/wire/forge/api/articles')->assertForbidden();
});

it('keeps an answer for the user and the tenant that it was asked for', function () {
    $desk = new Desk;
    [$answers, $tenant, $count] = [app(Answers::class), app(CurrentTenant::class), 0];
    Gate::define('publish', function (Editor $user) use ($tenant, $desk, &$count): bool {
        $count++;

        return $user->is($desk->ada) && $tenant->get()?->is($desk->forge) === true;
    });
    $allows = fn (Editor $user, Publication $in): bool => tap($answers, fn () => $tenant->set($in))->inspect('publish', user: $user)->allowed();
    $other = WireTestCase::editor('editor', $desk->forge);

    $answers->begin(isRead: true);
    expect([$allows($desk->ada, $desk->forge), $allows($desk->ada, $desk->anvil), $allows($other, $desk->forge), $allows($desk->ada, $desk->forge)])->toBe([true, false, false, true])->and($count)->toBe(3);
    $answers->begin(isRead: false);
    expect([$allows($desk->ada, $desk->forge), $allows($desk->ada, $desk->forge)])->toBe([true, true])->and($count)->toBe(5);

    // A write asks once too, since a subscription doesn't turn on what the request changes.
    $asked = 0;
    $isPaid = function (Publication $in) use ($answers, $tenant, $desk, &$asked): bool {
        $tenant->set($in);

        return $answers->isSubscribed(function () use ($in, $desk, &$asked): bool {
            $asked++;

            return $in->is($desk->forge);
        });
    };
    expect([$isPaid($desk->forge), $isPaid($desk->anvil), $isPaid($desk->forge)])->toBe([true, false, true])->and($asked)->toBe(2);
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
    actingAs($desk->ada)->postJson('/wire/confirm-password', ['password' => 'secret-password'])->assertCreated();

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

it('neither searches, filters nor sorts by a field that the resource keeps from programs', function () {
    $desk = new Desk;
    Article::query()->whereKey($desk->article->id)->update(['section' => 'news']);
    app()->instance(WiredArticleResource::class, new class extends ArticleResource
    {
        public function table(Columns $article): Table
        {
            return Table::make([TextColumn::make($article->title)])->searchable([$article->section, $article->issue->title])->defaultSort($article->section)
                ->filters([SelectFilter::make($article->section)->options(['news' => 'News']), SelectFilter::relationship($article->issue->title), QueryFilter::make('status')->queryUsing(fn ($query) => $query->whereNull('status'))])
                ->tabs([Tab::make('news')->filter($article->section, 'news')])
                ->recordActions([DeleteAction::make()])->toolbarActions([DeleteBulkAction::make()]);
        }

        public function api(Columns $article): ApiAccess
        {
            return ApiAccess::read()->withoutFields([$article->section, $article->issue_id, $article->status]);
        }
    });
    $token = WireTestCase::token($desk->ada);
    $path = '/wire/forge/api/articles';

    WireTestCase::wire($token, 'GET', $path)->assertOk();
    foreach (['filter[section]=news', 'filter[issue]='.$desk->issue->id, 'filter[status]=1', 'search=news', 'sort=section', 'tab=news'] as $query) {
        WireTestCase::wire($token, 'GET', "{$path}?{$query}")->assertUnprocessable();
    }
});

it('names in an outcome only the records that the user may view', function () {
    $desk = new Desk;
    $token = WireTestCase::token($desk->ada);
    $other = Article::query()->create(['issue_id' => $desk->issue->id, 'author_id' => $desk->ada->id, 'title' => 'Sealed']);
    Gate::before(fn (Editor $user, string $ability, array $on): ?bool => $ability === 'update' && ($on[0] ?? null) instanceof Article && $on[0]->title === 'Sealed' ? false : null);
    $run = fn (): TestResponse => WireTestCase::wire($token, 'POST', '/wire/forge/api/articles/actions/move-selected', ['selection' => ['keys' => [$desk->article->id, $other->id]], 'input' => ['number' => $desk->issue->id]]);

    $run()->assertOk()->assertJsonPath('records.0.title', 'Borrowing')->assertJsonMissingPath('records.1.title')->assertDontSee('Sealed');

    app()->instance(WiredArticleResource::class, new class extends ArticleResource
    {
        public function api(Columns $article): ApiAccess
        {
            return ApiAccess::read()->bulkAction(MoveSelected::class)->representation(fn (Article $article): CommentLine => new CommentLine($article->id, 'An article'));
        }
    });
    $run()->assertOk()->assertJsonMissingPath('records.0.title')->assertDontSee('Borrowing');
});

it('runs once on a record, whose key has one spelling', function () {
    $desk = new Desk;
    $token = WireTestCase::token($desk->ada);
    $path = '/wire/forge/api/articles';
    $key = $desk->article->id;
    WireTestCase::wire($token, 'GET', "{$path}/%20{$key}")->assertNotFound();
    WireTestCase::wire($token, 'GET', "{$path}/+{$key}")->assertNotFound();
    $run = fn (array $selection): TestResponse => WireTestCase::wire($token, 'POST', "{$path}/actions/move-selected", ['selection' => $selection, 'input' => ['number' => $desk->issue->id]]);

    expect($run(['keys' => [$key, (string) $key, " {$key}", "+{$key}"]])->assertOk()->json('records.*.outcome'))->toBe(['succeeded', 'rejected', 'rejected']);
    DB::enableQueryLog();
    $run(['all' => true, 'except' => range(1, 10_001)])->assertUnprocessable()->assertJsonPath('errors.0.pointer', '/selection/except');
    $run(['keys' => range(1, 100_001)])->assertUnprocessable()->assertJsonPath('errors.0.pointer', '/selection/keys');
    expect(array_filter(DB::getQueryLog(), fn (array $query): bool => str_contains($query['query'], 'from "articles"')))->toBe([]);
});

it('searches the resources that the token reads whole', function () {
    $desk = new Desk;
    Series::query()->create(['publication_id' => $desk->forge->id, 'issue_id' => $desk->issue->id, 'title' => 'Borrowed', 'beat' => 'film']);
    $token = WireTestCase::token($desk->ada);
    $path = '/wire/forge/api/search';

    WireTestCase::wire($token, 'GET', "{$path}?search=borrow")->assertOk()->assertJsonCount(1)->assertJsonPath('0.resource', 'articles')->assertJsonPath('0.results.0.title', 'Borrowing');
    WireTestCase::wire($token, 'GET', "{$path}?search=lending")->assertOk()->assertExactJson([]);
    WireTestCase::wire($token, 'GET', $path)->assertOk()->assertExactJson([]);
    WireTestCase::wire(WireTestCase::token($desk->ada, grant: Grant::make(AiScope::Write)), 'GET', "{$path}?search=borrow")->assertOk()->assertExactJson([]);
    WireTestCase::wire(WireTestCase::token(WireTestCase::editor('stringer', $desk->forge)), 'GET', "{$path}?search=borrow")->assertOk()->assertExactJson([]);
    WireTestCase::wire(WireTestCase::token($desk->ada, 'feed'), 'GET', '/feed/api/search?search=borrow')->assertNotFound();
});

it("writes through the resource's own writes", function () {
    $desk = new Desk;
    $calls = new ArrayObject;
    app()->instance(WiredArticleResource::class, new class($calls) extends ArticleResource
    {
        /** @param ArrayObject<int, string> $calls */
        public function __construct(private readonly ArrayObject $calls) {}

        public function createRecord(Model $article, array $inputs): Model
        {
            $this->calls[] = 'create';

            return parent::createRecord($article, $inputs);
        }

        public function saveRecord(Model $article, array $inputs): void
        {
            $this->calls[] = 'save';
            parent::saveRecord($article, $inputs);
        }

        public function deleteRecord(Model $article): bool
        {
            $this->calls[] = 'delete';

            return (bool) $article->update(['title' => 'Shelved']);
        }

        public function api(Columns $article): ApiAccess
        {
            return ApiAccess::read()->create()->update()->delete()->bulkAction(DeleteBulkAction::class);
        }
    });
    $token = WireTestCase::token($desk->ada);
    $path = '/wire/forge/api/articles';
    $id = WireTestCase::wire($token, 'POST', $path, ['title' => 'Lifetimes', 'issue_id' => $desk->issue->id, 'author_id' => $desk->ada->id])->assertCreated()->json('id');
    assert(is_int($id));

    WireTestCase::wire($token, 'PATCH', "{$path}/{$id}", ['title' => 'Owning'], ['If-Match' => '*'])->assertOk();
    WireTestCase::wire($token, 'DELETE', "{$path}/{$id}", headers: ['If-Match' => '*'])->assertNoContent();
    WireTestCase::wire($token, 'POST', "{$path}/actions/delete", ['selection' => ['keys' => [$desk->article->id]]])->assertOk();
    expect($calls->getArrayCopy())->toBe(['create', 'save', 'delete', 'delete'])->and(Article::query()->whereKey($id)->value('title'))->toBe('Shelved');
});

/** @param array<string, mixed> $body */
function refusedAction(string $token, string $action, array $body): mixed
{
    travel(61)->seconds();

    return WireTestCase::wire($token, 'POST', "/wire/forge/api/articles/actions/{$action}", $body)->assertUnprocessable()->json('errors.0.detail');
}

it('tells no record from no selection', function () {
    $desk = new Desk;
    $token = WireTestCase::token($desk->ada);
    $empty = 'Nothing is selected. Select a record first.';

    foreach ([['keys' => []], (object) [], ['all' => true, 'search' => 'nowhere']] as $none) {
        WireTestCase::wire($token, 'POST', '/wire/forge/api/articles/actions/move-selected', ['selection' => $none, 'input' => ['number' => $desk->issue->id]])->assertOk()->assertExactJson(['data' => null, 'records' => []]);
    }
    expect(refusedAction($token, 'move', ['selection' => ['keys' => []]]))->toBe($empty)
        ->and(refusedAction($token, 'move-selected', []))->toBe('This action runs on a selection of records: send their `keys`, or `all`.')
        ->and(refusedAction($token, 'move', []))->toBe('This action runs on one record: name its key alone.');
});

it('runs an action on no record with an empty selection, and refuses one that names a record', function () {
    app()->instance(WiredArticleResource::class, new class extends ArticleResource
    {
        public function indexHeaderActions(): array
        {
            return [CountArticles::class];
        }

        public function api(Columns $article): ApiAccess
        {
            return ApiAccess::read()->action(CountArticles::class);
        }
    });
    $desk = new Desk;
    $token = WireTestCase::token($desk->ada);
    $path = '/wire/forge/api/articles/actions/count-articles';

    foreach ([[], ['selection' => (object) []], ['selection' => ['keys' => []]]] as $none) {
        WireTestCase::wire($token, 'POST', $path, $none)->assertOk()->assertExactJson(['data' => null, 'records' => []]);
    }
    WireTestCase::wire($token, 'POST', $path, ['selection' => ['keys' => [(string) $desk->article->id]]])->assertUnprocessable()->assertJsonPath('errors.0.pointer', '/selection');
});

it('ignores what an action does not know', function () {
    $desk = new Desk;
    $sent = ['selection' => ['keys' => [(string) $desk->article->id]], 'input' => ['number' => $desk->issue->id, 'reason' => 'Late'], 'script' => 'sweep'];

    WireTestCase::wire(WireTestCase::token($desk->ada), 'POST', '/wire/forge/api/articles/actions/move', $sent)->assertOk()->assertJsonPath('records.0.outcome', 'succeeded');
});

it('draws a trend for a program beside what the resource withholds, and writes nothing into a locked form', function () {
    $desk = new Desk;
    $desk->article->update(['printed_at' => now()]);
    app()->instance(WiredIssueResource::class, new class extends IssueResource
    {
        public function form(Columns $issue): Form
        {
            return parent::form($issue)->disabledWhen(field($issue->note)->eq('closed'));
        }

        public function table(Columns $issue): Table
        {
            return Table::make([TextColumn::make($issue->title), SparklineColumn::trend($issue->articles->printed_at)->last(2)]);
        }

        public function infolist(Columns $issue): Infolist
        {
            return Infolist::make([TextEntry::make($issue->title), SparklineEntry::trend($issue->articles->printed_at)->last(2)]);
        }

        public function api(Columns $issue): ApiAccess
        {
            return ApiAccess::read()->update()->withoutFields([$issue->note]);
        }
    });
    $token = WireTestCase::token($desk->ada);
    $path = '/wire/forge/api/issues';
    $id = $desk->issue->id;

    WireTestCase::wire($token, 'GET', $path)->assertOk()->assertJsonPath('data.0.articles_trend_printed_at', [0, 1]);
    WireTestCase::wire($token, 'GET', "{$path}/{$id}")->assertOk()->assertJsonPath('articles_trend_printed_at', [0, 1])->assertJsonMissingPath('note');
    $document = WireTestCase::wire($token, 'GET', '/wire/forge/api/openapi.json')->assertOk()->getContent();
    expect($document)->toContain('"articles_trend_printed_at":{"type":["array","null"],"items":{"type":"number"}}');

    $desk->issue->update(['note' => 'closed']);
    WireTestCase::wire($token, 'PATCH', "{$path}/{$id}", ['title' => 'Reopened'], ['If-Match' => '*'])->assertUnprocessable();
    expect($desk->issue->refresh()->title)->not->toBe('Reopened');
});
