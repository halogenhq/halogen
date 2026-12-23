<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Wire;

use Halogen\Ai\AiAccess;
use Halogen\Api\ApiAccess;
use Halogen\Eloquent\Columns;
use Halogen\GlobalSearch\GlobalSearch;
use Halogen\Tests\Fixtures\Newsroom\Series;
use Halogen\Tests\Fixtures\Newsroom\SeriesResource;
use Halogen\Tests\Fixtures\Newsroom\SeriesTags;

final class WiredSeriesResource extends SeriesResource
{
    public function globalSearch(Columns $series): GlobalSearch
    {
        return GlobalSearch::make([$series->title, $series->beat])->detailsUsing(fn (Series $series): array => ['Beat' => (string) $series->beat]);
    }

    public function api(Columns $series): ApiAccess
    {
        return ApiAccess::read()->relationManager(SeriesTags::class)->withoutFields([$series->beat]);
    }

    public function ai(Columns $series): AiAccess
    {
        return AiAccess::read()->relationManager(SeriesTags::class)->withoutFields([$series->beat]);
    }
}
