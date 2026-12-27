<?php

declare(strict_types=1);

// #region resources/file-library/migration
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('folders', function (Blueprint $table): void {
            $table->id();
            $table->string('name');
            $table->foreignId('parent_id')->nullable()->constrained('folders');
            $table->timestamps();
        });
        Schema::create('assets', function (Blueprint $table): void {
            $table->id();
            $table->string('title');
            $table->string('file');
            $table->foreignId('folder_id')->nullable()->constrained();
            $table->timestamps();
        });
        Schema::create('campaigns', function (Blueprint $table): void {
            $table->id();
            $table->string('name');
            $table->foreignId('picture_id')->constrained('assets');
            $table->timestamps();
        });
    }
};
// #endregion resources/file-library/migration
