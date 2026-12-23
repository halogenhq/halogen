<?php

declare(strict_types=1);

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

// The tables of the repeater's page and of the relationship select's.
return new class extends Migration
{
    public function up(): void
    {
        Schema::create('guides', function (Blueprint $table): void {
            $table->id();
            $table->string('title');
            $table->json('tips')->nullable();
            $table->json('links')->nullable();
            $table->timestamps();
        });
        Schema::create('guide_steps', function (Blueprint $table): void {
            $table->id();
            $table->foreignId('guide_id')->constrained();
            $table->string('title');
            $table->integer('position');
            $table->timestamps();
        });
        Schema::create('product_supplier', function (Blueprint $table): void {
            $table->foreignId('supplier_id')->constrained();
            $table->foreignId('product_id')->constrained();
            $table->boolean('preferred')->default(false);
            $table->integer('lead_time_days')->nullable();
        });
        Schema::create('carousels', function (Blueprint $table): void {
            $table->id();
            $table->string('name');
            $table->timestamps();
        });
        Schema::create('slides', function (Blueprint $table): void {
            $table->id();
            $table->foreignId('carousel_id')->constrained();
            $table->string('heading');
            $table->morphs('target');
            $table->timestamps();
        });
    }
};
