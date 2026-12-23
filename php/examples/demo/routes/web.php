<?php

declare(strict_types=1);

use App\Http\Controllers\PostPreviewController;
use Illuminate\Support\Facades\Route;

Route::get('/posts/{post}/preview', PostPreviewController::class)->middleware('signed')->name('posts.preview');
