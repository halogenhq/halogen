<?php

declare(strict_types=1);

use Halogen\MediaLibrary\ShowFile;
use Illuminate\Support\Facades\Route;

// Only a page of someone who may see the media signs its URL.
Route::get('/media-library/files/{media}/{conversion?}', ShowFile::class)->whereNumber('media')->middleware('signed')->name('media-library.files.show');
