<?php

declare(strict_types=1);

namespace Halogen\Health;

use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Widgets\Context;
use Halogen\Widgets\EmptyState;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;
use Spatie\Health\ResultStores\StoredCheckResults\StoredCheckResult;

/** A card for each check, with its last result and what it found. */
final class HealthChecks extends StatsOverviewWidget
{
    public function content(Context $context): StatsOverview
    {
        return StatsOverview::make(array_values(collect(LatestRun::get()->checks)->map(self::card(...))->all()))
            ->emptyState(EmptyState::make(__('No results yet'))
                ->description(__('The checks run when health:check does, or when you run them here.'))
                ->icon(Icon::HeartPulse));
    }

    /** @return Stat<never> */
    private static function card(StoredCheckResult $check): Stat
    {
        [$icon, $color] = match ($check->status) {
            'ok' => [Icon::CircleCheck, Color::Success],
            'warning' => [Icon::TriangleExclamationPoint, Color::Warning],
            'skipped' => [Icon::CircleMinus, Color::Gray],
            default => [Icon::CircleX, Color::Danger],
        };
        $stat = Stat::make(CheckWords::label($check->name, $check->label), CheckWords::summary($check))->icon($icon)->color($color);
        $message = CheckWords::message($check);

        return $message === null ? $stat : $stat->description($message);
    }
}
