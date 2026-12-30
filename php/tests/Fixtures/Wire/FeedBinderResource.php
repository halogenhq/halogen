<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Wire;

use Halogen\Api\ApiAccess;
use Halogen\Eloquent\Columns;
use Halogen\Entries\FileEntry;
use Halogen\Entries\ImageEntry;
use Halogen\Entries\Infolist;
use Halogen\Entries\RepeatableEntry;
use Halogen\Entries\TextEntry;
use Halogen\Tests\Fixtures\Archive\Binder;
use Halogen\Tests\Fixtures\Archive\BinderResource;

final class FeedBinderResource extends BinderResource
{
    public function infolist(Columns $binder): Infolist
    {
        return Infolist::make([
            FileEntry::make($binder->label)->disk('local')->visibleFor('publicize'),
            RepeatableEntry::relationship($binder->inner)->schema(Binder::class, fn (Columns $inner): array => [
                TextEntry::make($inner->name),
                ImageEntry::make($inner->label)->alt('Label')->disk('local'),
            ]),
        ]);
    }

    public function api(Columns $binder): ApiAccess
    {
        return ApiAccess::read();
    }
}
