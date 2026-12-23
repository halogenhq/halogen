<?php

declare(strict_types=1);

// #region resources/activity-log/8
use Illuminate\Support\Facades\Schedule;

Schedule::command('halogen:prune')->hourly();
// #endregion resources/activity-log/8
