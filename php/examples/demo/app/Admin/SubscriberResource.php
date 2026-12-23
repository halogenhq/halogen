<?php

declare(strict_types=1);

namespace App\Admin;

use App\Admin\Widgets\AudienceGrowth;
use App\Admin\Widgets\SubscribersByStatus;
use App\Enums\SubscriberStatus;
use App\Models\Subscriber;
use Halogen\Action\Page;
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
use Halogen\Resource;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Table\TernaryFilter;
use Halogen\Table\TextColumn;
use Illuminate\Support\Str;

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
        ])->columns(2);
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

    public function headerWidgets(): array
    {
        return [AudienceGrowth::make()->on(Page::Index), SubscribersByStatus::make()->on(Page::Index)];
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
