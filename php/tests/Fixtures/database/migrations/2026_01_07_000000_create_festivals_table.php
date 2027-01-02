<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Query\Expression;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('festivals', function (Blueprint $table) {
            $table->id();
            $table->string('title');
            $table->text('programme')->nullable();
            $table->text('notes')->nullable();
            $table->integer('minutes')->nullable();
            $table->json('speakers')->default(new Expression("('[]')"));
            $table->json('sections')->default(new Expression("('[]')"));
            $table->json('contracts')->default(new Expression("('[]')"));
            $table->timestamps();
        });
        Schema::create('slots', function (Blueprint $table) {
            $table->id();
            $table->foreignId('festival_id')->constrained();
            $table->string('title');
            $table->integer('minutes')->default(30);
            $table->string('room')->nullable();
            $table->string('poster')->nullable();
            $table->string('pin')->nullable();
            $table->boolean('confirmed')->default(false);
            $table->boolean('secret')->default(false);
            $table->integer('position')->default(0);
            $table->timestamps();
        });
        Schema::create('cues', function (Blueprint $table) {
            $table->id();
            $table->foreignId('slot_id')->constrained();
            $table->string('name');
            $table->string('pin')->nullable();
            $table->timestamps();
        });
        Schema::create('bands', function (Blueprint $table) {
            $table->id();
            $table->string('name');
            $table->boolean('secret')->default(false);
            $table->timestamps();
        });
        Schema::create('band_festival', function (Blueprint $table) {
            $table->foreignId('festival_id')->constrained();
            $table->foreignId('band_id')->constrained();
            $table->integer('fee')->default(0);
            $table->string('stage')->default('Main');
            $table->string('pass')->nullable();
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('band_festival');
        Schema::dropIfExists('bands');
        Schema::dropIfExists('cues');
        Schema::dropIfExists('slots');
        Schema::dropIfExists('festivals');
    }
};
