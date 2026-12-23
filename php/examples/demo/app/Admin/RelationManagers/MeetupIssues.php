<?php

declare(strict_types=1);

namespace App\Admin\RelationManagers;

use App\Models\Meetup;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;

/** @extends LedIssues<Meetup> */
final class MeetupIssues extends LedIssues
{
    public function relationship(Columns $meetup): Relation
    {
        return $meetup->issues;
    }
}
