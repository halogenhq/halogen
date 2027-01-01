<?php

declare(strict_types=1);

use App\Http\Controllers\CommentController;
use App\Http\Controllers\LoginController;
use App\Http\Controllers\PostController;
use App\Http\Controllers\PostPreviewController;
use App\Http\Controllers\SubscriptionController;
use Illuminate\Foundation\Http\Middleware\PreventRequestForgery;
use Illuminate\Support\Facades\Route;

Route::view('/', 'welcome')->name('home');
Route::view('style-guide', 'style-guide')->name('style-guide');
Route::middleware('guest')->group(function (): void {
    Route::get('login', [LoginController::class, 'show'])->name('login');
    Route::post('login', [LoginController::class, 'store'])->name('login.store');
});

Route::get('subscriptions/{subscriber}/confirm', [SubscriptionController::class, 'confirm'])->whereNumber('subscriber')->middleware('signed')->name('subscriptions.confirm');
Route::get('posts/{post}/preview', PostPreviewController::class)->whereNumber('post')->middleware('signed')->name('posts.preview');
Route::post('posts/{post}/comments', [CommentController::class, 'store'])->whereNumber('post')->middleware('throttle:6,1')->name('posts.comments.store');
Route::get('read/{publication:slug}/{slug}', [PostController::class, 'show'])->name('posts.show');
// The newsletter's provider has no token against forgery, and signs its calls instead.
Route::webhooks('webhooks/newsletter', 'newsletter')->withoutMiddleware(PreventRequestForgery::class);
