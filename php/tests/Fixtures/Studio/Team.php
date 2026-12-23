<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Studio;

use Halogen\Eloquent\Columns;
use Halogen\Tests\Fixtures\Admin\UserResource;
use Halogen\Tests\Fixtures\Models\User;
use Halogen\Widgets\Context;
use Halogen\Widgets\TableWidget;
use Halogen\Widgets\WidgetTable;

/** @extends TableWidget<User> */
final class Team extends TableWidget
{
    protected string $resource = UserResource::class;

    public function content(Context $context, WidgetTable $table, Columns $columns): WidgetTable
    {
        return $table->recordActions();
    }
}
