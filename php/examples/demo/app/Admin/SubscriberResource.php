<?php

declare(strict_types=1);

namespace App\Admin;

use App\Enums\SubscriberStatus;
use App\Mail\ConfirmSubscription;
use App\Models\Subscriber;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Form\CheckboxList;
use Halogen\Form\Form;
use Halogen\Form\Hidden;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Notification;
use Halogen\RedirectPage;
use Halogen\Resource;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Schema\Operation;
use Halogen\Schema\Status;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Table\TernaryFilter;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Mail;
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
        Mail::to($subscriber->email)->queue((new ConfirmSubscription($subscriber))->afterCommit());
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
            TextEntry::make($subscriber->source)->label(__('Subscribed from'))->labels(['website' => __('Website'), 'panel' => __('Panel'), 'import' => __('Import')]),
            TextEntry::make($subscriber->confirmed_at)->label(__('Confirmed'))->since()->dateTooltip()->placeholder(__('Not yet')),
        ]);
    }

    public function table(Columns $subscriber): Table
    {
        return Table::make([
            TextColumn::make($subscriber->email)->sortable()->searchable(),
            TextColumn::make($subscriber->first_name)->sortable()->searchable(),
            TextColumn::make($subscriber->last_name)->searchable(),
            TextColumn::make($subscriber->status)->badge()->labels(SubscriberStatus::options())->colors(self::statusColors()),
            TextColumn::make($subscriber->created_at)->label(__('Subscribed'))->date()->sortable(),
        ])->filters([
            SelectFilter::enum($subscriber->status)->default(SubscriberStatus::Subscribed)->alwaysVisible(),
            TernaryFilter::nullable($subscriber->confirmed_at)->label(__('Confirmed'))->default(true),
        ]);
    }

    /** @return list<string> */
    private static function editions(Subscriber $subscriber): array
    {
        return array_values(array_map(__(...), array_filter(Subscriber::EDITIONS, fn (string $edition): bool => in_array($edition, $subscriber->interests ?? [], true), ARRAY_FILTER_USE_KEY)));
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
