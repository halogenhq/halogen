<?php

declare(strict_types=1);

// #region resources/activity-log/8
// #region reference/commands/19
use Illuminate\Support\Facades\Schedule;

Schedule::command('halogen:prune')->hourly();
// #endregion reference/commands/19
// #endregion resources/activity-log/8
