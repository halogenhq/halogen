<?php

declare(strict_types=1);

// #region test-and-deploy/workers/6
use Illuminate\Support\Facades\Schedule;

Schedule::command('halogen:prune')->daily();
Schedule::command('queue:prune-batches')->daily();
// #endregion test-and-deploy/workers/6
