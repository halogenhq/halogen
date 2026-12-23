<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('categories', function (Blueprint $table): void {
            $table->id();
            $table->foreignId('publication_id')->constrained()->cascadeOnDelete();
            $table->foreignId('parent_id')->nullable()->constrained('categories')->nullOnDelete();
            $table->string('name');
            $table->string('slug');
            $table->string('color', 7)->nullable();
            $table->string('icon')->nullable();
            // The section's place in the website's menu, from 1.
            $table->integer('position')->default(0);
            $table->timestamps();

            $table->unique(['publication_id', 'slug']);
            $table->index('parent_id');
            $table->index(['publication_id', 'name']);
            $table->index(['publication_id', 'position']);
        });
    }
};
