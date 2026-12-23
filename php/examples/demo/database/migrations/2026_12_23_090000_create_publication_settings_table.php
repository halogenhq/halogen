<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('publication_settings', function (Blueprint $table): void {
            $table->id();
            $table->string('site_name');
            $table->string('tagline')->nullable();
            $table->string('contact_email');
            $table->boolean('comments_enabled_by_default');
            $table->text('structured_data')->nullable();
            $table->unsignedInteger('lock_version')->default(1);
            $table->timestamps();
        });
    }
};
