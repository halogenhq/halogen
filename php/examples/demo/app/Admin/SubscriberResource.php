<?php

declare(strict_types=1);

namespace App\Admin;

use App\Enums\SubscriberStatus;
use App\Models\Subscriber;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\Hidden;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Table\TernaryFilter;
use Halogen\Table\TextColumn;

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
                ->columnSpanFull(),
            TextInput::make($subscriber->first_name)->required()->maxLength(100),
            TextInput::make($subscriber->last_name)->nullable()->maxLength(100),
            Hidden::make($subscriber->source)->default('panel'),
        ]);
    }

    public function table(Columns $subscriber): Table
    {
        return Table::make([
            TextColumn::make($subscriber->email)->sortable()->searchable(),
            TextColumn::make($subscriber->first_name)->sortable()->searchable(),
            TextColumn::make($subscriber->last_name)->searchable(),
            TextColumn::make($subscriber->status)->badge()->labels(SubscriberStatus::options())->colors([
                SubscriberStatus::Pending->value => Color::Warning,
                SubscriberStatus::Subscribed->value => Color::Success,
                SubscriberStatus::Bounced->value => Color::Danger,
            ]),
            TextColumn::make($subscriber->created_at)->label(__('Subscribed'))->date()->sortable(),
        ])->filters([
            SelectFilter::enum($subscriber->status)->default(SubscriberStatus::Subscribed)->alwaysVisible(),
            TernaryFilter::nullable($subscriber->confirmed_at)->label(__('Confirmed'))->default(true),
        ]);
    }
}
