<?php

declare(strict_types=1);

use App\Admin\Actions\RebuildSearchIndex;
use App\Admin\Pages\SettingsPage;
use App\Enums\IssueStatus;
use App\Enums\MeetupKind;
use App\Enums\Role;
use App\Jobs\ReindexPost;
use App\Models\Issue;
use App\Models\Meetup;
use App\Models\Post;
use App\Models\Venue;
use App\Notifications\IssueEmail;
use Illuminate\Http\UploadedFile;
use Illuminate\Support\Facades\Bus;
use Illuminate\Support\Facades\Notification;
use Illuminate\Support\Facades\Queue;
use Illuminate\Support\Testing\Fakes\PendingBatchFake;
use Tests\TestCase;

use function Pest\Laravel\get;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;

it('sends an editor their own test of an issue, once it has a section', function () {
    Notification::fake();
    $editor = actAs(Role::Editor);
    $issue = Issue::query()->whereBelongsTo(magazine())->where('status', IssueStatus::Draft)->firstOrFail();
    postJson("/admin/forge/issues/{$issue->id}/actions/send-test-issue")->assertRedirect();
    Notification::assertSentTo($editor, IssueEmail::class, fn (IssueEmail $email): bool => $email->issue->is($issue) && $email->toMail($editor)->subject === $issue->subject);
    Notification::assertCount(1);
    expect($issue->refresh()->status)->toBe(IssueStatus::Draft);

    $issue->forceFill(['sections' => []])->save();
    postJson("/admin/forge/issues/{$issue->id}/actions/send-test-issue")->assertForbidden();
    actAs(Role::Author);
    postJson("/admin/forge/issues/{$issue->id}/actions/send-test-issue")->assertForbidden();
});

it('plans a meetup at the venue that an organiser reads about, in Hanoi time', function () {
    actAs(Role::Moderator);
    $venue = Venue::query()->firstOrFail();
    $run = "/admin/forge/venues/{$venue->id}/actions/schedule-meetup";
    $input = ['title' => 'WASI evening', 'kind' => 'workshop', 'starts_at' => '2027-05-06T11:30:00Z', 'ends_at' => '2027-05-06T13:30:00Z'];
    postJson($run, [...$input, 'ends_at' => '2027-05-06T10:00:00Z'])->assertUnprocessable();
    $answer = postJson($run, $input);
    $meetup = Meetup::query()->where('title', 'WASI evening')->firstOrFail();
    $answer->assertRedirect("/admin/forge/meetups/{$meetup->id}/edit");
    expect($meetup->only('venue_id', 'kind', 'capacity'))->toBe(['venue_id' => $venue->id, 'kind' => MeetupKind::Workshop, 'capacity' => $venue->capacity]);

    actAs(Role::Author);
    postJson($run, $input)->assertForbidden();
});

it("adds the speakers' decks beside those that a meetup holds", function () {
    actAs(Role::Moderator);
    $meetup = Meetup::query()->firstOrFail();
    $meetup->forceFill(['slides' => ['slides/first.pdf'], 'slide_names' => ['slides/first.pdf' => 'opening.pdf']])->save();
    $file = UploadedFile::fake()->createWithContent('Tokio in 2027.pdf', "%PDF-1.4\n%%EOF");
    $token = post("/admin/forge/uploads?resource=meetups&action=upload-slides&field=slides&record={$meetup->id}", ['file' => $file], ['Accept' => 'application/json'])->assertOk()->json('token');
    postJson("/admin/forge/meetups/{$meetup->id}/actions/upload-slides", ['slides' => [$token]])->assertRedirect()->assertSessionHasNoErrors();
    $meetup->refresh();
    expect($meetup->slides)->toHaveCount(2)->and(array_keys($meetup->slide_names))->toBe($meetup->slides)
        ->and(array_values($meetup->slide_names))->toBe(['opening.pdf', 'Tokio in 2027.pdf']);

    actAs(Role::Author);
    postJson("/admin/forge/meetups/{$meetup->id}/actions/upload-slides", ['slides' => []])->assertForbidden();
});

it("streams a writer's fees to the admins alone", function () {
    actAs(Role::Admin);
    $writer = persona(Role::Contributor);
    Post::query()->whereBelongsTo($writer)->update(['fee' => null]);
    Post::query()->whereBelongsTo($writer)->oldest('id')->firstOrFail()->forceFill(['title' => 'Rust, "in" the kernel', 'fee' => 1_500_000, 'published_at' => '2026-10-01 02:00:00'])->save();
    $url = (string) post("/admin/forge/staff/{$writer->id}/actions/download-fee-statement", headers: ['X-Inertia' => 'true'])->assertStatus(409)->headers->get('X-Inertia-Location');
    $statement = get($url)->assertOk()->assertDownload(__(':name fee statement', ['name' => $writer->name], 'en').'.csv');
    expect($statement->streamedContent())->toBe("Title,\"Published at\",\"Fee (VND)\"\n\"Rust, \"\"in\"\" the kernel\",2026-10-01T02:00:00Z,1500000\n");

    actAs(Role::Editor);
    post("/admin/forge/staff/{$writer->id}/actions/download-fee-statement")->assertForbidden();
});

it('puts the fees of the selected writers in one file', function () {
    actAs(Role::Admin);
    [$author, $writer] = [persona(Role::Author), persona(Role::Contributor)];
    Post::query()->update(['fee' => null]);
    foreach ([[$writer, 'Rust, "in" the kernel', 1_500_000], [$author, 'Laravel in Hue', 900_000]] as [$owner, $title, $fee]) {
        Post::query()->oldest('id')->whereNull('fee')->firstOrFail()->forceFill(['user_id' => $owner->id, 'title' => $title, 'fee' => $fee, 'published_at' => '2026-10-01 02:00:00'])->save();
    }
    $url = (string) post('/admin/forge/staff/bulk-actions/download-fee-statements', ['keys' => [(string) $writer->id, (string) $author->id]], ['X-Inertia' => 'true'])->assertStatus(409)->headers->get('X-Inertia-Location');
    expect(get($url)->assertOk()->assertDownload('Fee statements.csv')->streamedContent())
        ->toBe("Writer,Title,\"Published at\",\"Fee (VND)\"\n\"{$author->name}\",\"Laravel in Hue\",2026-10-01T02:00:00Z,900000\n\"{$writer->name}\",\"Rust, \"\"in\"\" the kernel\",2026-10-01T02:00:00Z,1500000\n");
});

it("rebuilds a title's search index on the search worker, and nobody else's", function () {
    actAs(Role::Viewer);
    postJson('/admin/forge/website/settings/actions/rebuild-search-index')->assertForbidden();
    actAs(Role::Editor);
    Queue::fake([ReindexPost::class]);
    postJson('/admin/forge/website/settings/actions/rebuild-search-index')->assertRedirect();
    Queue::assertPushed(ReindexPost::class, Post::query()->whereBelongsTo(magazine())->count());

    Bus::fake();
    postJson('/admin/forge/website/settings/actions/rebuild-search-index')->assertRedirect();
    TestCase::assertActionQueued(SettingsPage::class, RebuildSearchIndex::class);
    Bus::assertBatched(fn (PendingBatchFake $batch): bool => $batch->queue() === 'search');
});

it('selects the posts of whoever has no bulk action for them', function () {
    actAs(Role::Contributor);
    expect(get('/admin/forge/posts')->assertOk()->inertiaProps('resource.table.selectable'))->toBeTrue();
});
