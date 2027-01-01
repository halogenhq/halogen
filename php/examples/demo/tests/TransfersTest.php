<?php

declare(strict_types=1);

use App\Admin\Widgets\AgendaOverview;
use App\Enums\Role;
use App\Enums\SubscriberStatus;
use App\Mail\ConfirmSubscription;
use App\Models\AgendaItem;
use App\Models\Post;
use App\Models\Publication;
use App\Models\Subscriber;
use Illuminate\Http\UploadedFile;
use Illuminate\Support\Facades\Mail;
use Illuminate\Support\Facades\URL;
use Tests\TestCase;

use function Pest\Laravel\from;
use function Pest\Laravel\get;

/** @param array<string, string> $input */
function upload(string $list, string $sheet, array $input = []): void
{
    from("http://localhost/admin/forge/{$list}")
        ->post("/admin/forge/{$list}/imports", ['file' => UploadedFile::fake()->createWithContent('sheet.csv', $sheet), ...$input])
        ->assertRedirect("http://localhost/admin/forge/{$list}")->assertSessionHasNoErrors();
}

/**
 * @param  array<string, mixed>  $asked
 * @return list<string> The lines of the file that the browser gets.
 */
function download(string $list, array $asked): array
{
    $url = (string) from("http://localhost/admin/forge/{$list}")->post("/admin/forge/{$list}/exports", ['format' => 'csv', ...$asked], ['X-Inertia' => 'true'])->assertConflict()->headers->get('X-Inertia-Location');

    return explode("\r\n", trim(get($url)->assertOk()->streamedContent(), "\u{FEFF}\r\n"));
}

it('starts the double opt-in of a sheet\'s new readers, and keeps those on the list', function () {
    Mail::fake();
    actAs(Role::Moderator);
    $forge = Publication::query()->where('slug', 'forge')->firstOrFail();
    $known = Subscriber::query()->whereBelongsTo($forge)->where('status', SubscriberStatus::Subscribed)->whereNotNull('last_name')->firstOrFail();
    upload('subscribers', "E-mail;First name;Last name;Editions\r\nMai@Example.com;Mai;;weekly, events\r\n{$known->email};Renamed;;\r\n", ['options' => '{"send_confirmation":true}']);

    $new = Subscriber::query()->where('email', 'mai@example.com')->sole();
    expect($new->only('publication_id', 'source', 'status', 'interests', 'locale', 'confirmed_at'))
        ->toBe(['publication_id' => $forge->id, 'source' => 'import', 'status' => SubscriberStatus::Pending, 'interests' => ['weekly', 'events'], 'locale' => 'en', 'confirmed_at' => null])
        ->and($known->refresh()->only('first_name', 'last_name', 'status'))->toBe(['first_name' => 'Renamed', 'last_name' => $known->last_name, 'status' => SubscriberStatus::Subscribed]);
    Mail::assertQueuedOnce(ConfirmSubscription::class);
    Mail::assertQueued(ConfirmSubscription::class, fn (ConfirmSubscription $email): bool => $email->hasTo($new->email));

    upload('subscribers', "Email,First name\r\nlan@example.com,Lan\r\n");
    Mail::assertQueuedOnce(ConfirmSubscription::class);

    get("/subscriptions/{$new->id}/confirm")->assertForbidden();
    preg_match('~href="([^"]*/subscriptions/[^"]*)"~', ConfirmSubscription::for($new)->render(), $link);
    get(html_entity_decode($link[1] ?? ''))->assertOk();
    expect($new->refresh()->status)->toBe(SubscriberStatus::Subscribed)->and($new->confirmed_at)->not()->toBeNull();
    $new->forceFill(['status' => SubscriberStatus::Bounced])->save();
    get(URL::signedRoute('subscriptions.confirm', $new))->assertOk();
    expect($new->refresh()->status)->toBe(SubscriberStatus::Bounced);
});

it('keeps the readers\' addresses out of a sponsor\'s report', function () {
    actAs(Role::Moderator);
    $lines = download('subscribers', ['columns' => ['email', 'name'], 'options' => ['mask_addresses' => true]]);

    expect(count($lines))->toBeGreaterThan(1)->and(implode('', $lines))->toMatch('/[a-z0-9]•••@/')->not()->toMatch('/[a-z0-9]{2,}@/');
});

it('files a partner\'s feed once, however often it comes', function () {
    actAs(Role::Editor);
    $feed = "Title;Original URL;Excerpt;Category;Licence ends\r\nAsync traits land;https://partner.example/async-traits;What changes for libraries;Gardening;31/12/2026\r\n";
    upload('posts', $feed);
    upload('posts', $feed);

    $post = Post::query()->where('canonical_url', 'https://partner.example/async-traits')->sole();
    expect([$post->title, $post->category?->name, $post->expires_on?->toDateString(), $post->published])->toBe(['Async traits land', 'News', '2026-12-31', false]);
});

it('exports the posts with where they first ran, and a writer\'s fees to those who see them', function () {
    actAs(Role::Editor);
    $post = Post::query()->whereNotNull('canonical_url')->whereRelation('publication', 'slug', 'forge')->with('tags')->firstOrFail();
    expect(download('posts', ['columns' => ['canonical_url', 'tags__name'], 'keys' => [(string) $post->id]]))->toHaveCount(2)
        ->and(download('posts', ['columns' => ['canonical_url'], 'keys' => [(string) $post->id]])[1])->toBe($post->canonical_url);

    $writer = persona(Role::Author);
    expect(implode(',', download("staff/{$writer->id}/relations/posts", [])))->not()->toContain('Fee')->not()->toContain('Nhuận bút');
    from('http://localhost/admin/forge/staff')->postJson("/admin/forge/staff/{$writer->id}/relations/posts/exports", ['columns' => ['fee']])->assertUnprocessable();
    actAs(Role::Admin);
    expect(download("staff/{$writer->id}/relations/posts", ['columns' => ['title', 'fee']]))->not()->toHaveCount(1);
});

it('sums up a meetup\'s programme, and exports its slots alone for the venue', function () {
    /** @var TestCase $this */
    actAs(Role::Editor);
    AgendaItem::query()->where('meetup_id', 6)->update(['confirmed' => true, 'starts_at' => '18:00', 'minutes' => 30]);
    AgendaItem::query()->where('meetup_id', 6)->oldest('position')->firstOrFail()->forceFill(['confirmed' => false, 'starts_at' => '23:45'])->save();
    $slots = AgendaItem::query()->where('meetup_id', 6)->orderBy('position')->get()->map(fn (AgendaItem $slot): string => str_contains($slot->title, ' ') ? "\"{$slot->title}\"" : $slot->title)->values()->all();

    $figures = $this->panel(tenant: Publication::query()->where('slug', 'forge')->firstOrFail())->widgetData(AgendaOverview::class, 'meetups/6/agenda-items');
    expect(array_column($figures['stats'], 'value'))->toBe([count($slots), count($slots) - 1, '00:15']);
    expect(array_slice(download('meetups/6/agenda-items', ['columns' => ['title']]), 1))->toBe($slots);
});
