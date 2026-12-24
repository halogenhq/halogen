<?php

declare(strict_types=1);

namespace App\Write;

use App\Admin\MeetupResource as StaffMeetupResource;
use App\Models\Meetup;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\HasNavigationBadge;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Schema\NavigationBadge;
use Halogen\Table\Calendar;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use SortDirection;

/**
 * The community's meetups as the writers read them, on a list and on its calendar, to pitch their posts around. The community
 * team runs them in /admin, so the portal's open no page.
 *
 * @extends \Halogen\Resource<Meetup>
 */
final class MeetupResource extends Resource implements HasNavigationBadge
{
    protected string $model = Meetup::class;

    public function isScopedToTenant(): bool
    {
        return false;
    }

    public function navigationIcon(): Icon
    {
        return Icon::CalendarDays;
    }

    public function navigationSort(): int
    {
        return 2;
    }

    public function navigationBadge(): ?NavigationBadge
    {
        return StaffMeetupResource::weekBadge();
    }

    public function recordTitle(Columns $meetup): Column
    {
        return $meetup->title;
    }

    public function form(Columns $meetup): Form
    {
        return Form::make([]);
    }

    public function table(Columns $meetup): Table
    {
        return Table::make([
            TextColumn::make($meetup->title)->searchable()->sortable()->cardTitle(),
            TextColumn::make($meetup->starts_at)->dateTime()->sortable()->cardMeta(),
            TextColumn::relationship($meetup->venue->name)->label(__('Venue'))->placeholder(__('Online'))->cardMeta(),
        ])
            ->defaultSort($meetup->starts_at, SortDirection::Descending)
            ->calendar(Calendar::make($meetup->starts_at)->end($meetup->ends_at)->withoutMoves());
    }
}
