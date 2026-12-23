<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Query\Expression;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        // MySQL takes a JSON column's default as an expression alone.
        $emptyList = new Expression("('[]')");

        Schema::create('meetups', function (Blueprint $table) use ($emptyList): void {
            $table->id();
            $table->foreignId('venue_id')->nullable()->index()->constrained()->restrictOnDelete();
            $table->string('title')->index();
            $table->string('kind')->default('talk');
            $table->string('level')->default('open');
            $table->timestamp('starts_at')->index();
            $table->timestamp('ends_at')->nullable();
            $table->timestamp('registration_closes_at')->nullable();
            $table->boolean('online')->default(false);
            $table->string('stream_url')->nullable();
            $table->string('stream_key')->nullable();
            $table->integer('capacity')->nullable();
            $table->integer('reserved_seats')->default(0);
            $table->boolean('paid')->default(false);
            $table->bigInteger('price')->nullable();
            $table->json('hashtags')->default($emptyList);
            $table->string('keywords')->nullable();
            $table->json('languages')->default($emptyList);
            $table->json('audiences')->default($emptyList);
            $table->json('description')->nullable();
            $table->json('slides')->default($emptyList);
            $table->json('slide_names')->default(new Expression("('{}')"));
            $table->json('speakers')->default($emptyList);
            $table->timestamp('cancelled_at')->nullable();
            $table->text('cancellation_reason')->nullable();
            $table->timestamps();
        });
    }
};
