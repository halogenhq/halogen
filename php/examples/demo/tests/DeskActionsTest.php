<?php

declare(strict_types=1);

use App\Admin\Actions\RebuildSearchIndex;
use App\Enums\IssueStatus;
use App\Enums\Role;
use App\Mail\FeeStatementMail;
use App\Models\Issue;
use App\Models\Meetup;
use App\Models\Post;
use App\Notifications\IssueEmail;
use Carbon\CarbonImmutable;
use Halogen\ActivityLog\ActivityLogEntry;
use Halogen\Documents\KeptDocument;
use Halogen\Operations\FinishedJob;
use Halogen\Operations\TaskResource;
use Illuminate\Http\UploadedFile;
use Illuminate\Support\Facades\Bus;
use Illuminate\Support\Facades\Mail;
use Illuminate\Support\Facades\Notification;
use Illuminate\Support\Facades\Storage;
use Illuminate\Support\Str;
use Illuminate\Support\Testing\Fakes\PendingBatchFake;
use Spatie\LaravelPdf\Facades\Pdf;
use Tests\TestCase;

use function Pest\Laravel\get;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;

it('sends an editor their own test of an issue, once it has a section', function () {
    Notification::fake();
    $editor = actAs(Role::Editor);
    $issue = Issue::query()->whereBelongsTo(magazine())->where('status', IssueStatus::Draft)->firstOrFail();
    $issue->forceFill(['subject' => '{{ first_name }}, Rust 1.92 lands'])->save();
    postJson("/admin/forge/issues/{$issue->id}/actions/send-test-issue")->assertRedirect();
    $subject = Str::before($editor->name, ' ').', Rust 1.92 lands';
    Notification::assertSentTo($editor, IssueEmail::class, fn (IssueEmail $email): bool => $email->issue->is($issue) && $email->toMail($editor)->subject === $subject);
    Notification::assertCount(1);
    expect($issue->refresh()->status)->toBe(IssueStatus::Draft);

    $issue->forceFill(['sections' => []])->save();
    postJson("/admin/forge/issues/{$issue->id}/actions/send-test-issue")->assertForbidden();
    actAs(Role::Author);
    postJson("/admin/forge/issues/{$issue->id}/actions/send-test-issue")->assertForbidden();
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

it("prints, keeps and emails a writer's fee statement of a month", function () {
    TestCase::assertPluginConforms('documents');
    Mail::fake();
    $pdf = Pdf::fake();
    $admin = actAs(Role::Admin);
    $writer = persona(Role::Contributor);
    $writer->forceFill(['locale' => 'vi'])->saveQuietly();
    [$first, $second] = Post::query()->whereBelongsTo($writer)->oldest('id')->limit(2)->pluck('id');
    Post::query()->whereBelongsTo($writer)->update(['fee' => null]);
    $underWay = CarbonImmutable::now('Asia/Ho_Chi_Minh')->startOfMonth();
    $month = $underWay->subMonth();
    // The second came out in the last minute of the month before, in Hanoi.
    Post::query()->whereKey($first)->update(['title' => '<b>Ownership</b>', 'fee' => 1_500_000, 'published' => true, 'published_at' => $month->addMinute()->utc()]);
    Post::query()->whereKey($second)->update(['title' => 'Lifetimes', 'fee' => 500_000, 'published' => true, 'published_at' => $month->subMinute()->utc()]);

    $key = $month->format('Y-m');
    // The month under way gets no statement before it ends.
    postJson("/admin/forge/staff/{$writer->id}/actions/open-fee-statement", ['key' => $underWay->format('Y-m')])->assertInvalid('key');
    postJson("/admin/forge/staff/{$writer->id}/actions/open-fee-statement", ['key' => $key])->assertRedirect()->assertSessionHasNoErrors();
    expect(session('inertia.flash_data.file.name'))->toBe("Bảng nhuận bút {$writer->name} {$month->format('m-Y')}.pdf");
    $pdf->assertViewIs('documents.fee-statement');
    $pdf->assertSee(["Bảng nhuận bút {$month->format('m/Y')}", '&lt;b&gt;Ownership', "1\u{a0}500\u{a0}000"]);
    $pdf->assertDontSee('Lifetimes');

    // A fee that changes later leaves the statement that the writer was sent.
    Post::query()->whereKey($first)->update(['fee' => 2_000_000]);
    postJson("/admin/forge/staff/{$writer->id}/actions/email-fee-statement", ['key' => $key, 'to' => $writer->email])->assertRedirect()->assertSessionHasNoErrors();
    Mail::assertQueued(FeeStatementMail::class, fn (FeeStatementMail $mail): bool => $mail->hasTo($writer->email));
    $kept = KeptDocument::query()->sole();
    expect($kept->version)->toBe(1)->and(str_starts_with((string) $kept->made_by, $admin->name))->toBeTrue();

    actAs(Role::Editor);
    postJson("/admin/forge/staff/{$writer->id}/actions/open-fee-statement", ['key' => $key])->assertForbidden();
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

it('hands the statements of the whole staff over under the bell', function () {
    Storage::fake('local');
    $admin = actAs(Role::Admin);
    postJson('/admin/forge/staff/actions/download-all-fee-statements')->assertRedirect();
    $message = $admin->notifications()->latest('id')->firstOrFail()->data;
    expect(data_get($message, 'status'))->toBe('success')->and(data_get($message, 'actions.0.label'))->toBe('Download');
    $open = data_get($message, 'actions.0.runUrl');
    assert(is_string($open));

    post($open)->assertRedirect();
    $download = session('inertia.flash_data.file.downloadUrl');
    assert(is_string($download));
    $statements = get($download)->assertOk()->assertHeader('Content-Disposition', "attachment; filename*=UTF-8''Fee%20statements.csv")->streamedContent();
    expect(substr_count($statements, "\n"))->toBe(Post::query()->whereNotNull('fee')->count() + 1);

    actAs(Role::Editor);
    postJson('/admin/forge/staff/actions/download-all-fee-statements')->assertForbidden();
    post($open)->assertNotFound();
});

it("rebuilds a title's search index on the search worker, and nobody else's", function () {
    $rebuild = '/admin/forge/operations/operations-tasks/rebuild-search-index/actions/rebuild-search-index';
    actAs(Role::Viewer);
    postJson($rebuild)->assertForbidden();
    ActivityLogEntry::query()->delete();
    $editor = actAs(Role::Editor);
    postJson($rebuild)->assertRedirect();
    $reindexed = ActivityLogEntry::query()->where('event', 'reindexed')->pluck('record_key');
    expect($reindexed->sort()->values()->all())->toBe(Post::query()->whereBelongsTo(magazine())->pluck('id')->map(strval(...))->sort()->values()->all());
    $task = get('/admin/forge/operations/operations-tasks')->assertOk()->inertiaProps('records.data.0');
    expect($task)->toMatchArray(['outcome' => 'succeeded', 'started_by' => "{$editor->name} (Editor)"])
        ->and(FinishedJob::query()->where('name', 'rebuild-search-index')->count())->toBe(2);

    Bus::fake();
    postJson($rebuild)->assertRedirect();
    TestCase::assertActionQueued(TaskResource::class, RebuildSearchIndex::class);
    Bus::assertBatched(fn (PendingBatchFake $batch): bool => $batch->queue() === 'search');
});

it('selects the posts of whoever has no bulk action for them', function () {
    actAs(Role::Contributor);
    expect(get('/admin/forge/posts')->assertOk()->inertiaProps('resource.table.selectable'))->toBeTrue();
});
