<?php

declare(strict_types=1);

use App\Http\Controllers\LoginController;
use App\Http\Controllers\PostPreviewController;
use App\Http\Controllers\SubscriptionController;
use Illuminate\Support\Facades\Route;

Route::middleware('guest')->group(function (): void {
    Route::get('login', [LoginController::class, 'show'])->name('login');
    Route::post('login', [LoginController::class, 'store'])->middleware('throttle:5,1')->name('login.store');
});

Route::get('subscriptions/{subscriber}/confirm', [SubscriptionController::class, 'confirm'])->middleware('signed')->name('subscriptions.confirm');
Route::get('posts/{post}/preview', PostPreviewController::class)->middleware('signed')->name('posts.preview');
