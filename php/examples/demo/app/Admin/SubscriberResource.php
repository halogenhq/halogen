<?php

declare(strict_types=1);

namespace App\Admin;

use App\Admin\Actions\EmailSelectedSubscribers;
use App\Admin\Actions\RemindPendingReaders;
use App\Admin\Actions\UnsubscribeSelected;
use App\Admin\Widgets\AudienceGrowth;
use App\Admin\Widgets\SubscribersByStatus;
use App\Enums\SubscriberStatus;
use App\Models\Subscriber;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\ExportBulkAction;
use Halogen\Action\ImportAction;
use Halogen\Action\Page;
use Halogen\Ai\AiAccess;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Export\Csv;
use Halogen\Export\ExportColumn;
use Halogen\Export\Exporter;
use Halogen\Export\Xlsx;
use Halogen\Form\CheckboxList;
use Halogen\Form\Form;
use Halogen\Form\Hidden;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\GlobalSearch\GlobalSearch;
use Halogen\Imports\ImportColumn;
use Halogen\Imports\Importer;
use Halogen\Notification;
use Halogen\RedirectPage;
use Halogen\Resource;
use Halogen\Schema\Color;
use Halogen\Schema\FiltersLayout;
use Halogen\Schema\Icon;
use Halogen\Schema\Operation;
use Halogen\Schema\SearchMode;
use Halogen\Schema\Status;
use Halogen\Table\CustomSummary;
use Halogen\Table\DateConstraint;
use Halogen\Table\DateFilter;
use Halogen\Table\FiltersSection;
use Halogen\Table\QueryBuilder;
use Halogen\Table\SelectConstraint;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Table\TernaryFilter;
use Halogen\Table\TextColumn;
use Halogen\Table\TextConstraint;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Str;

use function Halogen\Form\field;

/** @extends \Halogen\Resource<Subscriber> */
final class SubscriberResource extends Resource
{
    protected string $model = Subscriber::class;

    public function recordTitle(Columns $subscriber): Column
    {
        return $subscriber->email;
    }

    public function tenantOwnershipRelationship(Columns $subscriber): Relation
    {
        return $subscriber->publication;
    }

    public function navigationGroup(): string
    {
        return Desk::Audience->value;
    }

    public function navigationIcon(): Icon
    {
        return Icon::Mail;
    }

    public function navigationSort(): int
    {
        return 1;
    }

    public function globalSearch(Columns $subscriber): GlobalSearch
    {
        return GlobalSearch::make([$subscriber->email, $subscriber->first_name, $subscriber->last_name]);
    }

    public function form(Columns $subscriber): Form
    {
        return Form::make([
            TextInput::make($subscriber->email)
                ->email()
                ->required()
                ->maxLength(255)
                ->unique()
                ->placeholder('reader@example.com')
                ->suffixIcon(Icon::Mail)
                // A reader can't subscribe twice in two cases.
                ->dehydrateStateUsing(fn (string $email): string => Str::lower($email))
                ->columnSpanFull(),
            TextInput::make($subscriber->first_name)->required()->maxLength(100),
            TextInput::make($subscriber->last_name)->nullable()->maxLength(100),
            Select::enum($subscriber->status)->required()->default(SubscriberStatus::Pending),
            Select::language($subscriber->locale)->label(__('Language'))->only('en', 'vi')->default('en'),
            CheckboxList::make($subscriber->interests)
                ->label(__('Editions'))
                ->options(array_map(__(...), Subscriber::EDITIONS))
                ->columns(2)
                ->columnSpanFull(),
            Hidden::make($subscriber->source)->default('panel'),
            // One who confirmed at a meetup's desk needs no email.
            Toggle::make($subscriber->input('send_confirmation'))
                ->label(__('Send confirmation email'))
                ->helperText(__('Mails the link that confirms the address, as the website does.'))
                ->default(true)
                ->visibleOn(Operation::Create)
                ->visibleWhen(field($subscriber->status)->eq(SubscriberStatus::Pending))
                ->columnSpanFull(),
        ])->columns(2);
    }

    public function onInputs(Model $subscriber, array $inputs): void
    {
        if ($subscriber->status !== SubscriberStatus::Pending || ($inputs['send_confirmation'] ?? false) !== true) {
            return;
        }
        // The mail's link needs the reader, and the queue may be quicker than the transaction.
        DB::afterCommit(fn () => $subscriber->sendConfirmation());
        if ($subscriber->source === 'import') {
            return;
        }
        Notification::make(__('Confirmation email sent'))
            ->body($subscriber->email)
            ->status(Status::Info)
            ->send();
    }

    // The team adds readers one after another from support requests.
    public function createPageRedirect(Model $subscriber): RedirectPage
    {
        return RedirectPage::Index;
    }

    public function infolist(Columns $subscriber): Infolist
    {
        return Infolist::make([
            TextEntry::make($subscriber->email)->icon(Icon::Mail)->inlineLabel()->copyable(),
            TextEntry::make($subscriber->status)->badge()->labels(SubscriberStatus::options())->colors(self::statusColors()),
            TextEntry::computed('editions', fn (Subscriber $subscriber): array => self::editions($subscriber))->list()->bulleted()->placeholder(__('No edition')),
            TextEntry::make($subscriber->locale)->label(__('Language'))->languageName(),
            TextEntry::make($subscriber->source)->label(__('Subscribed from'))->labels(self::sources()),
            TextEntry::make($subscriber->confirmed_at)->label(__('Confirmed'))->since()->dateTooltip()->placeholder(__('Not yet')),
        ]);
    }

    public function table(Columns $subscriber): Table
    {
        return Table::make([
            // The newsletter desk reads in how many languages the listed readers read, before it decides on an edition.
            TextColumn::make($subscriber->email)
                ->sortable()
                ->searchableIndividually()
                ->summarize(CustomSummary::make('languages', DB::raw('count(distinct locale)'))->label(__('Languages'))),
            TextColumn::computed('name', fn (Subscriber $subscriber): string => trim("{$subscriber->first_name} {$subscriber->last_name}"))
                ->label(__('Full name'))
                ->sortableBy($subscriber->first_name, $subscriber->email)
                ->searchableBy($subscriber->first_name, $subscriber->last_name)
                ->searchableIndividually(),
            TextColumn::make($subscriber->status)->badge()->labels(SubscriberStatus::options())->colors(self::statusColors()),
            TextColumn::make($subscriber->created_at)->label(__('Subscribed'))->date()->sortable(),
        ])->filters([
            SelectFilter::enum($subscriber->status)->default(SubscriberStatus::Subscribed)->alwaysVisible(),
            TernaryFilter::nullable($subscriber->confirmed_at)->label(__('Confirmed'))->default(true),
            DateFilter::make($subscriber->created_at)->label(__('Subscribed')),
            // A sponsor's report or a cleanup starts from a segment, such as last year's imports that never confirmed.
            QueryBuilder::make()->label(__('Rules'))->alwaysVisible()->constraints([
                TextConstraint::make($subscriber->email),
                TextConstraint::make($subscriber->first_name),
                TextConstraint::make($subscriber->last_name)->nullable(),
                SelectConstraint::enum($subscriber->status),
                SelectConstraint::make($subscriber->locale)->label(__('Language'))->options(['en' => __('English'), 'vi' => __('Vietnamese')]),
                SelectConstraint::make($subscriber->source)->label(__('Subscribed from'))->options(self::sources()),
                DateConstraint::make($subscriber->created_at)->label(__('Subscribed')),
                DateConstraint::make($subscriber->confirmed_at)->label(__('Confirmed'))->nullable(),
            ]),
        ])
            ->toolbarActions([ExportBulkAction::make(), UnsubscribeSelected::class, EmailSelectedSubscribers::class, DeleteBulkAction::make()])
            // The team sets several filters before it looks at the list, and folds them away to read it.
            ->filtersLayout(FiltersLayout::BeforeContentCollapsible)
            ->deferFilters()
            ->filtersFormSchema([
                FiltersSection::make(__('Subscription'), ['status', 'confirmed_at', 'created_at']),
                FiltersSection::make(__('Segment'), ['builder'])->description(__('Readers who match every rule, or any rule of an Or group.'))->collapsible(),
            ])
            ->striped()
            // A search names a reader by their address, which neither the browser nor a saved view keeps.
            ->withoutQueryPersistence()
            ->withoutSavedViews()
            // A part of an address or of a name finds a reader among a million through an index.
            ->searchMode(SearchMode::Trigram)
            // The team narrows the list rather than reading it to its end.
            ->countLimit(10_000)
            ->extremePaginationLinks()
            ->paginated([25, 50, 100])
            ->defaultPaginationPageOption(50)
            ->lazyLoaded();
    }

    public function indexHeaderActions(): array
    {
        return [RemindPendingReaders::class, ImportAction::make()];
    }

    /** The newsletter's mailing service takes a workbook. A sponsor's report shows who reads the edition, and not how to write to them. */
    public function export(Columns $subscriber): Exporter
    {
        return Exporter::make([
            ExportColumn::make($subscriber->email)->stateUsing(
                fn (Subscriber $subscriber, SubscriberExportOptions $options): string => $options->mask_addresses ? self::masked($subscriber->email) : $subscriber->email,
            ),
        ])->formats(new Xlsx, new Csv)->options(SubscriberExportOptions::class, fn (Columns $options): array => [
            Toggle::make($options->mask_addresses)
                ->label(__('Mask the addresses'))
                ->helperText(__("For a sponsor's report. The mailing service needs the whole addresses.")),
        ]);
    }

    /** The sign-up sheets of the meetups and the lists of partner newsletters, whose English headers map in every language. */
    public function import(Columns $subscriber): Importer
    {
        return Importer::make([
            ImportColumn::make($subscriber->email)->requiredMapping()->guess('E-mail', 'Email address')->example('ann@example.com'),
            ImportColumn::make($subscriber->first_name)->requiredMapping()->guess('First name')->example('Ann'),
            // A sheet without the last name of a reader on the list keeps the one that they have.
            ImportColumn::make($subscriber->last_name)->ignoreBlankState()->guess('Last name')->example('Lee'),
            ImportColumn::make($subscriber->interests)->label(__('Editions'))->guess('Editions')->example('weekly, events'),
            ImportColumn::make($subscriber->locale)->label(__('Language'))->guess('Language')->example('en'),
        ])
            ->resolveRecord($subscriber->email)
            ->fillOnCreate($subscriber->source, 'import')
            ->fillOnCreate($subscriber->status, SubscriberStatus::Pending)
            ->fillOnCreateUsing($subscriber->input('send_confirmation'), fn (SubscriberImportOptions $options): bool => $options->send_confirmation)
            ->options(SubscriberImportOptions::class, fn (Columns $options): array => [
                Toggle::make($options->send_confirmation)
                    ->label(__('Send the confirmation email'))
                    ->helperText(__('Each new address in the file gets an email, and its reader gets the newsletter once they follow the link in it.')),
            ]);
    }

    // Readers' personal data stays out of AI clients, whoever connects them.
    public function ai(Columns $subscriber): AiAccess
    {
        return AiAccess::none();
    }

    public function headerWidgets(): array
    {
        return [AudienceGrowth::make()->on(Page::Index), SubscribersByStatus::make()->on(Page::Index)];
    }

    /** Such as m•••@example.com. */
    private static function masked(string $email): string
    {
        return Str::substr($email, 0, 1).'•••@'.Str::after($email, '@');
    }

    /** @return list<string> */
    private static function editions(Subscriber $subscriber): array
    {
        return array_values(array_map(__(...), array_filter(Subscriber::EDITIONS, fn (string $edition): bool => in_array($edition, $subscriber->interests ?? [], true), ARRAY_FILTER_USE_KEY)));
    }

    /** @return array<string, string> */
    private static function sources(): array
    {
        return ['website' => __('Website'), 'panel' => __('Panel'), 'import' => __('Import')];
    }

    /** @return array<string, Color> By the status. */
    private static function statusColors(): array
    {
        return [
            SubscriberStatus::Pending->value => Color::Warning,
            SubscriberStatus::Subscribed->value => Color::Success,
            SubscriberStatus::Bounced->value => Color::Danger,
        ];
    }
}
