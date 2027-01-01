<?php

declare(strict_types=1);

// #region panels/pages/own-html
use Illuminate\Support\Facades\Route;

Route::view('/packing-board', 'packing-board')->middleware(['auth', 'can:open-admin']);
// #endregion panels/pages/own-html
