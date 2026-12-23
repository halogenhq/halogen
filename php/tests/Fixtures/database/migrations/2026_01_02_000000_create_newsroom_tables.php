<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('publications', function (Blueprint $table) {
            $table->id();
            $table->string('name');
            $table->string('slug')->unique();
            $table->timestamps();
        });
        Schema::create('publication_user', function (Blueprint $table) {
            $table->foreignId('publication_id')->constrained();
            $table->foreignId('user_id')->constrained();
        });
        Schema::create('issues', function (Blueprint $table) {
            $table->id();
            $table->foreignId('publication_id')->constrained();
            $table->string('title');
            $table->unsignedInteger('revision')->default(0);
            $table->timestamps();
        });
        Schema::create('articles', function (Blueprint $table) {
            $table->id();
            $table->foreignId('issue_id')->constrained();
            $table->foreignId('author_id')->constrained('users');
            $table->string('title');
            $table->timestamps();
        });
        Schema::create('tags', function (Blueprint $table) {
            $table->id();
            $table->foreignId('publication_id')->constrained();
            $table->string('name');
            $table->timestamps();
        });
        Schema::create('venues', function (Blueprint $table) {
            $table->id();
            $table->string('name');
            $table->timestamps();
        });
        Schema::create('publication_venue', function (Blueprint $table) {
            $table->foreignId('publication_id')->constrained();
            $table->foreignId('venue_id')->constrained();
        });
    }
};
