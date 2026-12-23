<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('meetups', function (Blueprint $table) {
            $table->id();
            $table->string('format');
            $table->json('levels');
            $table->integer('seats');
            $table->json('rooms');
            $table->boolean('is_free');
            $table->json('topics');
            $table->string('country')->nullable();
            $table->string('time_zone');
            $table->json('languages');
            $table->json('tags');
            $table->text('keywords')->nullable();
            $table->json('links');
            $table->json('sponsors');
            $table->string('color')->nullable();
            $table->string('tint')->default('');
            $table->string('icon');
            $table->integer('noise');
            $table->json('ages')->nullable();
            $table->json('markup');
            $table->string('door_code')->nullable();
            $table->string('phone')->nullable()->unique();
            $table->time('opens_at')->nullable();
            $table->timestamp('party_at')->nullable();
            $table->timestamp('starts_at')->nullable();
            $table->timestamp('ends_at')->nullable();
            $table->string('serial')->nullable();
            $table->timestamps();
        });
        Schema::create('places', function (Blueprint $table) {
            $table->id();
            $table->string('code');
            $table->timestamps();
        });
    }

    public function down(): void
    {
        array_map(Schema::dropIfExists(...), ['meetups', 'places']);
    }
};
