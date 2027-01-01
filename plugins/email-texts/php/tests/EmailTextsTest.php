<?php

declare(strict_types=1);

namespace Halogen\EmailTexts\Tests;

use Closure;
use Halogen\EmailTexts\CheckEmailTexts;
use Halogen\EmailTexts\EmailText;
use Halogen\EmailTexts\EmailTexts;
use Halogen\EmailTexts\HasEmailText;
use Halogen\EmailTexts\InteractsWithEmailText;
use Halogen\EmailTexts\LanguageText;
use Halogen\EmailTexts\LanguageTexts;
use Halogen\EmailTexts\ResetText;
use Halogen\EmailTexts\SendTest;
use Halogen\Notification;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\Schema\Status;
use Halogen\Testing\PanelResponse;
use Halogen\Testing\ResourceTester;
use Halogen\Testing\StoreFixtures;
use Illuminate\Foundation\Application;
use Illuminate\Mail\Mailable;
use Illuminate\Mail\Transport\ArrayTransport;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Mail;
use LogicException;
use PHPUnit\Framework\Attributes\DataProvider;
use Symfony\Component\Mime\Email;

final class EmailTextsTest extends TestCase
{
    private const string BUTTON = '<span data-type="mergeTag" data-id="track_button">{{ track_button }}</span>';

    private const string SCHEMAS = __DIR__.'/../resources/js/halogen';

    protected function setUp(): void
    {
        parent::setUp();
        config(['mail.default' => 'array']);
        $this->actingAs(Member::named('Ada'));
    }

    public function test_the_plugin_conforms(): void
    {
        $this->assertPluginConforms('email-texts', self::SCHEMAS);
        $this->assertPluginConforms('email-texts', self::SCHEMAS, 'teams');
    }

    public function test_the_store_conforms(): void
    {
        // The container holds the plugin of the panel that served last.
        $this->texts()->index();

        $this->assertStoreConforms(app(LanguageTexts::class, ['email' => OrderShipped::class]), new StoreFixtures(
            ['en', 'vi', 'ja'],
            outside: 'fr',
            update: ['en', fn (LanguageText $text) => $text->fill(['subject' => 'Ours', 'body' => self::body('Ours')])],
        ));
    }

    /** @param Closure(EmailText): EmailText $declare */
    #[DataProvider('refusals')]
    public function test_an_email_that_lacks_a_part_is_refused(Closure $declare, string $problem): void
    {
        $email = new class extends Mailable implements HasEmailText
        {
            use InteractsWithEmailText;

            /** @var Closure(EmailText): EmailText */
            public static Closure $declare;

            public static function emailText(EmailText $text): EmailText
            {
                return (self::$declare)($text);
            }

            public static function sample(): static
            {
                return new self;
            }

            public function emailTagValue(string $tag): null
            {
                return null;
            }
        };
        $email::$declare = $declare;

        $this->expectException(LogicException::class);
        $this->expectExceptionMessage($problem);
        EmailText::of($email::class);
    }

    /** @return array<string, array{Closure(EmailText): EmailText, string}> */
    public static function refusals(): array
    {
        $text = fn (EmailText $text): EmailText => OrderShipped::emailText($text);

        return [
            'a name of two words' => [fn (EmailText $email): EmailText => $text($email)->name('Order shipped'), 'name() in kebab case'],
            'no label' => [fn (EmailText $email): EmailText => $email->name('order-shipped'), 'has no label()'],
            'no default' => [fn (EmailText $email): EmailText => $email->name('order-shipped')->label('Order shipped'), 'has no defaultUsing()'],
            'a required tag that is none' => [fn (EmailText $email): EmailText => $text($email)->requiredTags('link'), 'names [link]'],
        ];
    }

    public function test_texts_for_tenants_need_a_panel_that_has_them(): void
    {
        $this->expectException(LogicException::class);
        $this->expectExceptionMessage('needs the [print] panel to have tenants');

        $this->boot(fn (): EmailTexts => EmailTexts::make()->tenantTexts());
    }

    public function test_what_the_plugin_directory_checks_boots(): void
    {
        $this->boot(CheckEmailTexts::make(...));

        $this->assertPanelBoots('print');
    }

    public function test_the_codes_text_goes_out_until_the_team_changes_it(): void
    {
        $email = $this->sent(new OrderShipped('Ada & <Co>'), 'en');

        $this->assertSame('Order #7 is on its way', $email->getSubject());
        $html = (string) $email->getHtmlBody();
        $this->assertStringContainsString('Hi Ada &amp; &lt;Co&gt;,', $html);
        $this->assertStringContainsString('track?a=1&amp;b=2', $html);
        $this->assertStringContainsString('class="button button-primary"', $html);
        $this->assertStringNotContainsString('mergeTag', $html);
        $text = (string) $email->getTextBody();
        $this->assertStringContainsString('Hi Ada & <Co>,', $text);
        $this->assertStringContainsString('Track: https://example.com/track?a=1&b=2', $text);

        $this->save('*', 'Off it goes: {{ customer_name }}', self::body('On its way.'))->assertSaved();
        $email = $this->sent(new OrderShipped('Ada & <Co>'), 'en');
        $this->assertSame('Off it goes: Ada & <Co>', $email->getSubject());
        $this->assertStringContainsString('On its way.', (string) $email->getHtmlBody());
        $this->assertSubject('Đơn #7 đã đi', 'vi');
    }

    public function test_a_language_without_a_text_reads_its_parents_then_the_fallbacks_where_the_code_has_none(): void
    {
        $this->leave('en', 'English', self::body('English'));
        // The code speaks Vietnamese and no French, so a French reader gets the team's English.
        foreach (['en-GB' => 'English', 'fr' => 'English', 'vi' => 'Đơn #7 đã đi'] as $locale => $subject) {
            $this->assertSubject($subject, $locale);
        }

        $this->leave('vi', 'Tiếng Việt', self::body('Tiếng Việt'));
        $this->assertSubject('Tiếng Việt', 'vi_VN');
        $this->assertSubject('Tiếng Việt', 'vi');
    }

    public function test_a_language_without_a_text_shows_the_one_that_goes_out(): void
    {
        $this->leave('en', 'The team\'s', self::body('The team\'s'));
        $this->assertSubject('The team\'s', 'ja');
        $this->assertSubject('Đơn #7 đã đi', 'vi');

        $this->texts()->index()
            ->assertTableColumnState('subject', 'Đơn {{ order_number }} đã đi', 'vi')
            ->assertTableColumnState('subject', 'The team\'s', 'ja')
            ->assertTableColumnState('state', 'default', 'ja');
        $this->texts()->edit('ja')
            ->assertProp('record.subject', 'The team\'s')
            ->assertProp('record.preview.subject', 'The team\'s')
            ->assertProp('record.default_subject', 'The team\'s');
    }

    public function test_the_languages_are_the_panels_content_locales(): void
    {
        $plugin = EmailTexts::make();
        $this->boot(fn (): EmailTexts => $plugin, fn (Panel $panel): Panel => $panel->contentLocale('en', 'English')->contentLocale('fr', 'French'));
        $this->assertPanelBoots('print');

        $this->assertSame(['en' => 'English', 'fr' => 'French'], $plugin->locales());
    }

    public function test_a_text_whose_tag_is_gone_is_marked_and_the_default_goes_out(): void
    {
        $this->leave('en', 'Hi {{ nickname }}', self::body('Hi'));
        $this->leave('vi', 'Chào', '<p>Chào</p>');
        $this->assertSubject('Order #7 is on its way', 'en');
        $this->assertSubject('Đơn #7 đã đi', 'vi');

        $this->texts()->index()->assertCountTableRecords(3)
            ->assertTableColumnState('language', 'English', 'en')
            ->assertTableColumnState('state', 'needs_attention', 'en')
            ->assertTableColumnState('state', 'needs_attention', 'vi')
            ->assertTableColumnState('state', 'default', 'ja');
        $this->texts()->edit('en')->assertProp('heading.subheading', 'This text isn\'t sent, because the email has no {{ nickname }} any more. The default goes out.');
    }

    public function test_a_save_refuses_a_tag_that_the_email_hasnt_and_keeps_the_ones_it_needs(): void
    {
        $this->save('*', 'Hi {{ nickname }}', self::body('Hi'))->assertInvalid(['subject']);
        // A subject is text, so it takes no tag of HTML.
        $this->save('*', '{{ track_button }}', self::body('Hi'))->assertInvalid(['subject']);
        $this->save('*', 'Hi', '<p>Hi</p>')->assertInvalid(['body']);

        $this->assertDatabaseCount('halogen_email_texts', 0);
    }

    public function test_a_save_over_an_older_version_writes_nothing(): void
    {
        $opened = $this->version();
        $this->save($opened, 'First', self::body('First'))->assertSaved();
        $this->save($opened, 'Late', self::body('Late'));
        $this->assertSubject('First', 'en');

        $this->save($this->version(), 'Second', self::body('Second'))->assertSaved();
        $this->assertSubject('Second', 'en');
    }

    public function test_a_save_from_before_a_reset_writes_nothing_over_the_text_after_it(): void
    {
        $this->save('*', 'Before', self::body('Before'))->assertSaved();
        $opened = $this->version();
        $this->texts()->callAction(ResetText::class, 'en')->assertRedirect();
        $this->save('*', 'After', self::body('After'))->assertSaved();

        $this->save($opened, 'Late', self::body('Late'));

        $this->assertSubject('After', 'en');
    }

    public function test_the_preview_draws_the_sample_around_the_draft(): void
    {
        $this->actingAs(Member::named('Bao'));

        $page = $this->texts()->show('en')
            ->assertProp('record.preview.values.customer_name', ['text' => 'Sample'])
            ->assertProp('record.preview.subject', 'Order {{ order_number }} is on its way');
        $button = $page->prop('record.preview.values.track_button.html');
        $this->assertIsString($button);
        $this->assertStringContainsString('track?a=1&amp;b=2', $button);
        $frame = $page->prop('record.preview.frame');
        $this->assertIsString($frame);
        $this->assertSame(1, substr_count($frame, '<!--halogen-email-body-->'));
        $this->assertStringContainsString('.button-primary', $frame);

        $this->panel()->resource(BrokenTextResource::class)->show('en')->assertProp('record.preview.frame', null);
    }

    public function test_a_test_sends_the_saved_text_over_the_samples_values(): void
    {
        $this->save('*', 'Hi {{ customer_name }}', self::body('Hi'))->assertSaved();
        $before = count($this->outbox());
        $this->actingAs(Member::named('Bao'));
        $this->texts()->callAction(SendTest::class, 'en', ['address' => 'bao@example.com'])->assertForbidden();
        $this->actingAs(Member::named('Ada'));
        $this->texts()->callAction(SendTest::class, 'en', ['address' => 'ada@example.com'])->assertRedirect();

        $sent = array_slice($this->outbox(), $before);
        $this->assertCount(1, $sent);
        $this->assertSame('[Test] Hi Sample', $sent[0]->getSubject());
        $this->assertSame('ada@example.com', $sent[0]->getTo()[0]->getAddress());
    }

    public function test_a_test_that_fails_points_to_the_log(): void
    {
        $this->panel()->resource(BrokenTextResource::class)->callAction(SendTest::class, 'en', ['address' => 'ada@example.com'])
            ->assertNotification(Notification::make('The test can\'t be sent.')->body('The application\'s log says why.')->status(Status::Danger));
    }

    public function test_a_reset_takes_the_text_away(): void
    {
        $this->save('*', 'Ours', self::body('Ours'))->assertSaved();
        $this->actingAs(Member::named('Bao'));
        $this->texts()->callAction(ResetText::class, 'en')->assertForbidden();
        $this->assertSubject('Ours', 'en');

        $this->actingAs(Member::named('Ada'));
        $this->texts()->callAction(ResetText::class, 'en')->assertRedirect();
        $this->assertSubject('Order #7 is on its way', 'en');
    }

    public function test_those_who_only_read_change_nothing_and_others_see_nothing(): void
    {
        $this->get('/admin/email-texts/order-shipped/fr')->assertNotFound();
        $this->actingAs(Member::named('Bao'))->get('/admin/email-texts/order-shipped/en/edit')->assertForbidden();
        $this->actingAs(Member::named('Chi'))->get('/admin/email-texts/order-shipped/en')->assertForbidden();
    }

    public function test_each_tenant_has_texts_of_its_own_over_the_applications(): void
    {
        $forge = Team::query()->create(['name' => 'The Forge']);
        $anvil = Team::query()->create(['name' => 'The Anvil']);
        $this->leave('en', 'Everyone\'s', self::body('Everyone\'s'));
        $texts = $this->panel('teams', $forge)->resource(OrderShippedTextResource::class);
        $texts->show('en')->assertProp('record.state', 'default');
        $texts->edit('en')->assertProp('record.subject', 'Everyone\'s');

        $texts->update('en', ['subject' => 'The Forge\'s', 'body' => self::body('The Forge\'s')])->assertSaved();

        $this->assertSame('The Forge\'s', $this->sent(new OrderShipped(team: $forge), 'en')->getSubject());
        $this->assertSame('Everyone\'s', $this->sent(new OrderShipped(team: $anvil), 'en')->getSubject());
        $this->assertSubject('Everyone\'s', 'en');
        $this->assertDatabaseHas('halogen_email_texts', ['tenant' => (string) $forge->id, 'subject' => 'The Forge\'s']);
    }

    /**
     * @param  Closure(): EmailTexts  $plugin
     * @param  (Closure(Panel): Panel)|null  $configure
     */
    private function boot(Closure $plugin, ?Closure $configure = null): void
    {
        app()->register(new class(app(), $plugin, $configure ?? fn (Panel $panel): Panel => $panel) extends PanelProvider
        {
            /**
             * @param  Closure(): EmailTexts  $plugin
             * @param  Closure(Panel): Panel  $configure
             */
            public function __construct(Application $app, private readonly Closure $plugin, private readonly Closure $configure)
            {
                parent::__construct($app);
            }

            public function panel(): Panel
            {
                return ($this->configure)(Panel::make('print')->renderer(React::class)->accessFor('open-admin')->plugins([($this->plugin)()]));
            }
        });
    }

    private static function body(string $words): string
    {
        return "<p>{$words}</p><p>".self::BUTTON.'</p>';
    }

    private function texts(): ResourceTester
    {
        return $this->panel()->resource(OrderShippedTextResource::class);
    }

    /** The version of the text that its edit page shows. */
    private function version(): string
    {
        $version = $this->texts()->edit('en')->prop('record.$version');
        $this->assertIsString($version);

        return $version;
    }

    private function save(string $version, string $subject, string $body): PanelResponse
    {
        return $this->texts()->update('en', ['subject' => $subject, 'body' => $body], $version);
    }

    /** Keeps a text as an older release of the application left it. */
    private function leave(string $locale, string $subject, string $body): void
    {
        DB::table('halogen_email_texts')->insert([
            'email' => 'order-shipped', 'tenant' => '', 'locale' => $locale, 'subject' => $subject, 'body' => $body,
            'revision' => 1, 'created_at' => now(), 'updated_at' => now(),
        ]);
        Cache::memo()->forget('halogen-email-texts:');
    }

    private function sent(Mailable $email, string $locale): Email
    {
        Mail::to('reader@example.com')->locale($locale)->send($email);

        return $this->outbox()[count($this->outbox()) - 1];
    }

    private function assertSubject(string $subject, string $locale): void
    {
        $this->assertSame($subject, $this->sent(new OrderShipped, $locale)->getSubject());
    }

    /** @return list<Email> */
    private function outbox(): array
    {
        $transport = Mail::mailer('array')->getSymfonyTransport();
        $this->assertInstanceOf(ArrayTransport::class, $transport);
        $emails = [];
        foreach ($transport->messages() as $message) {
            $email = $message->getOriginalMessage();
            $this->assertInstanceOf(Email::class, $email);
            $emails[] = $email;
        }

        return $emails;
    }
}
