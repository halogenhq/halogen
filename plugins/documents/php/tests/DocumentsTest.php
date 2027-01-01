<?php

declare(strict_types=1);

namespace Halogen\Documents\Tests;

use Halogen\Action\ActionChange;
use Halogen\Action\Definition;
use Halogen\Documents\DocumentResource;
use Halogen\Documents\Documents;
use Halogen\Documents\DocumentSend;
use Halogen\Documents\EmailInput;
use Halogen\Documents\KeptDocument;
use Halogen\Documents\KeptDocuments;
use Halogen\Events\ActionRan;
use Halogen\Events\BulkActionRan;
use Halogen\Schema\Status;
use Halogen\Testing\ResourceTester;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Mail;
use Illuminate\Support\Facades\Session;
use Illuminate\Support\Facades\Storage;
use LogicException;

final class DocumentsTest extends TestCase
{
    protected function setUp(): void
    {
        parent::setUp();
        $this->actingAs(Member::named('Ada'));
    }

    private function orders(): ResourceTester
    {
        return $this->panel()->resource(OrderResource::class);
    }

    private function documents(): ResourceTester
    {
        return $this->panel()->resource(DocumentResource::class);
    }

    private function as(string $name): void
    {
        $this->flushSession();
        $this->actingAs(Member::named($name));
    }

    /** @param array<string, mixed> $attributes */
    private function order(array $attributes = []): Order
    {
        return Order::query()->create(['number' => '1001', 'customer' => 'Linh', 'email' => 'linh@example.com', ...$attributes]);
    }

    /** @return array<string, mixed> The file that the page opens. */
    private function opened(): array
    {
        $file = Session::get('inertia.flash_data.file');
        $this->assertIsArray($file);
        $this->assertSame('pdf', $file['viewer'] ?? null);

        /** @var array<string, mixed> */
        return $file;
    }

    private function keep(Order $order): KeptDocument
    {
        return app(KeptDocuments::class)->keep(Invoice::class, $order);
    }

    public function test_the_plugin_conforms(): void
    {
        $this->assertPluginConforms('documents');
        $this->assertPanelBoots();
    }

    public function test_an_invoice_opens_over_the_page_and_stays_as_it_was_made(): void
    {
        $order = $this->order();
        $this->orders()->callAction('open-invoice', $order)->assertRedirect();
        $file = $this->opened();
        $this->assertSame('Invoice 1001.pdf', $file['name']);
        $this->assertIsString($file['url']);
        $this->get($file['url'])->assertOk()->assertHeader('Content-Type', 'application/pdf');

        $kept = self::assertDocumentKept(Invoice::class, $order);
        $this->assertSame([1, 'Ada', 'invoice'], [$kept->version, $kept->made_by, $kept->document]);
        $this->orders()->callAction(OpenInvoice::class, $order);
        $this->assertDatabaseCount('halogen_documents', 1);

        $entry = app(KeptDocuments::class)->files(new Collection([$order]));
        $this->assertSame([[$kept->path, 'Invoice 1001.pdf']], array_map(fn ($one): array => [$one->path, $one->name], $entry[$order->id]));

        KeptDocument::query()->update(['tenant' => '7']);
        $this->assertSame($kept->id, self::assertDocumentKept(Invoice::class, $order)->id, 'One that a tenant keeps is found too.');
    }

    public function test_an_invoice_is_made_again_as_the_next_version(): void
    {
        $order = $this->order();
        $this->keep($order);
        $this->as('Cam');
        $this->orders()->callAction('remake-invoice', $order)->assertForbidden();

        $this->as('Ada');
        $this->orders()->callAction('remake-invoice', $order)->assertNotified(Status::Success, 'The document is made again.');
        $this->assertDatabaseCount('halogen_documents', 2);
        $this->assertSame(2, self::assertDocumentKept(Invoice::class, $order)->version);
    }

    public function test_an_invoice_that_two_users_make_again_at_once_gets_a_version_for_each(): void
    {
        $order = $this->order();
        $this->keep($order);
        $this->assertSame(3, app(KeptDocuments::class)->remake(RivalInvoice::class, $order)->version);
        $this->assertSame([1, 2, 3], KeptDocument::query()->orderBy('version')->pluck('version')->all());
    }

    public function test_the_view_escapes_the_record_and_speaks_its_language(): void
    {
        $this->keep($this->order(['customer' => '<script>alert(1)</script>', 'locale' => 'vi']));
        $this->pdf->assertViewIs('documents.invoice');
        $this->pdf->assertSee(['Hóa đơn 1001', '&lt;script&gt;']);
        $this->pdf->assertDontSee('<script>');
        $this->assertSame('en', app()->getLocale());
    }

    public function test_a_statement_is_of_the_month_that_the_user_chose_and_is_kept_nowhere(): void
    {
        $order = $this->order();
        $this->orders()->actionModal('open-statement', $order)->assertOk()->assertJsonPath('fill.key', '2026-12');
        $this->orders()->callAction('open-statement', $order, ['key' => '2026-11'])->assertRedirect();
        $this->assertSame("Statement {$order->id} 2026-11.pdf", $this->opened()['name']);
        $this->pdf->assertSee('Linh, 2026-11');
        $this->orders()->callAction('open-statement', $order, ['key' => '2025-01'])->assertInvalid('key');
        $this->assertDatabaseEmpty('halogen_documents');
    }

    public function test_the_documents_of_a_selection_open_in_one_file(): void
    {
        $this->orders()->callBulkAction('open-selected-invoice', [$this->order(), $this->order(['number' => '1002'])])->assertRedirect();
        $this->assertSame('Invoices.pdf', $this->opened()['name']);
        $this->assertDatabaseCount('halogen_documents', 2);
    }

    public function test_a_user_opens_no_document_of_a_record_that_they_may_not(): void
    {
        $this->orders()->callAction('open-invoice', $this->order(['number' => 'SECRET-1']))->assertForbidden();
        $this->assertDatabaseEmpty('halogen_documents');
    }

    public function test_an_email_carries_the_kept_invoice_and_is_remembered(): void
    {
        Mail::fake();
        Event::fake([ActionRan::class]);
        $order = $this->order();
        $this->as('Bao');
        $this->orders()->callAction('email-invoice', $order, ['to' => 'accounts@example.com'])->assertNotified(Status::Success, 'The email is on its way.');
        $this->assertSame('Bao', self::assertDocumentSent(Invoice::class, $order, 'accounts@example.com')->sent_by);
        $kept = KeptDocument::query()->sole();
        Mail::assertQueued(InvoiceMail::class, fn (InvoiceMail $mail): bool => $mail->hasTo('accounts@example.com') && $mail->file->is($kept));
        Event::assertDispatched(fn (ActionRan $event): bool => self::namesAddress($event->actionChanges, 'accounts@example.com'));
    }

    public function test_an_email_attaches_the_file_from_its_disk(): void
    {
        $order = $this->order();
        $kept = $this->keep($order);
        (new InvoiceMail($order, $kept))->assertHasAttachment($kept->toMailAttachment());
    }

    public function test_a_selection_is_emailed_to_each_records_own_address(): void
    {
        Mail::fake();
        Event::fake([BulkActionRan::class]);
        $this->orders()->callBulkAction('email-selected-invoice', [$this->order(), $this->order(['number' => '1002', 'email' => null])]);
        Mail::assertQueued(InvoiceMail::class, 1);
        $this->assertSame('linh@example.com', DocumentSend::query()->sole()->recipient);
        Event::assertDispatched(fn (BulkActionRan $event): bool => self::namesAddress($event->actionChanges, 'linh@example.com'));
    }

    public function test_an_email_waits_for_no_transaction(): void
    {
        Mail::fake();
        $order = $this->order();
        $kept = $this->keep($order);
        /** @var list<int> $levels */
        $levels = [];
        DocumentSend::creating(function () use (&$levels): void {
            $levels[] = DB::transactionLevel();
        });
        $this->orders()->callAction('email-invoice', $order, ['to' => 'accounts@example.com']);
        $this->orders()->callBulkAction('email-selected-invoice', [$order]);
        $this->documents()->callAction('email-kept-document', $kept, ['to' => 'accounts@example.com']);
        $this->assertSame(array_fill(0, 3, DB::transactionLevel()), $levels);
    }

    /** @param list<ActionChange> $changes */
    private static function namesAddress(array $changes, string $address): bool
    {
        return array_map(fn (ActionChange $change): array => [$change->name, $change->label, $change->old, $change->new], $changes) === [['recipient', 'Email address', null, $address]];
    }

    public function test_the_page_lists_opens_emails_and_deletes_the_kept_files(): void
    {
        Mail::fake();
        $order = $this->order();
        $kept = $this->keep($order);
        $this->as('Cam');
        $this->get('/admin/generated-documents')->assertForbidden();

        $this->as('Bao');
        $this->documents()->index()
            ->assertCanSeeTableRecords($kept)
            ->assertTableColumnState('name', 'Invoice 1001.pdf', $kept)
            ->assertTableColumnState('label', 'Invoice', $kept)
            ->assertTableColumnState('record', '1001', $kept);
        $this->panel()->list('generated-documents?filter[document]=statement')->assertCountTableRecords(0);
        $this->panel()->list('generated-documents?filter[created_at]=today')->assertCountTableRecords(1);
        $this->panel()->list('generated-documents?filter[created_at]=yesterday')->assertCountTableRecords(0);
        $this->documents()->callAction('open-kept-document', $kept)->assertRedirect();
        $this->assertSame('Invoice 1001.pdf', $this->opened()['name']);
        $this->documents()->callAction('email-kept-document', $kept, ['to' => 'accounts@example.com'])->assertForbidden();
        $this->documents()->callAction('delete', $kept)->assertForbidden();

        $this->as('Ada');
        $this->documents()->callAction('email-kept-document', $kept, ['to' => 'accounts@example.com'])->assertNotified(Status::Success, 'The email is on its way.');
        Mail::assertQueued(InvoiceMail::class, 1);
        $order->delete();
        $this->documents()->callAction('email-kept-document', $kept, ['to' => 'accounts@example.com'])->assertNotified(Status::Danger, 'The record no longer exists.');
        $this->documents()->callAction('delete', $kept)->assertValid();
        $this->assertModelMissing($kept);
        Storage::disk('local')->assertMissing($kept->path);
    }

    public function test_the_prune_deletes_the_files_past_their_retention(): void
    {
        $kept = $this->keep($this->order());
        $this->travel(364)->days();
        $this->assertSame(0, Artisan::call('halogen:prune'));
        $this->assertModelExists($kept);
        $this->travel(2)->days();
        $this->assertSame(0, Artisan::call('halogen:prune'));
        $this->assertModelMissing($kept);
        Storage::disk('local')->assertMissing($kept->path);
    }

    public function test_a_document_that_misses_what_an_action_needs_says_so(): void
    {
        /** @var Definition<Order, EmailInput> $definition */
        $definition = new Definition;
        foreach (['has no mailUsing()' => EmailStatement::class, 'keeps no file' => RemakeStatement::class] as $problem => $action) {
            try {
                app($action)->definition($definition);
                $this->fail("[{$action}] is taken.");
            } catch (LogicException $refused) {
                $this->assertStringContainsString($problem, $refused->getMessage());
            }
        }
        $this->expectExceptionMessage('have the ID [invoice]');
        Documents::make()->documents([Invoice::class, Invoice::class]);
    }
}
