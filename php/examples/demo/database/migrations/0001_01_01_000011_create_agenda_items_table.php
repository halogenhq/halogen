<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('agenda_items', function (Blueprint $table): void {
            $table->id();
            $table->foreignId('meetup_id')->constrained()->cascadeOnDelete();
            $table->string('title');
            $table->time('starts_at');
            $table->integer('minutes')->nullable();
            $table->integer('position')->default(0);
            $table->boolean('confirmed')->default(false);
            $table->timestamps();

            $table->index(['meetup_id', 'position']);
        });
    }
};
