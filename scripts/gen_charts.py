"""Generate article charts for 'Optimizing Loop Execution Without a JIT'."""
import matplotlib
matplotlib.use('Agg')
import matplotlib.pyplot as plt
import matplotlib.ticker as mticker
import numpy as np

import os
OUT = os.environ.get('CHART_OUT', 'charts')

# Palette (dataviz skill defaults, light mode)
BLUE = '#257de0'
ORANGE = '#f47230'
AQUA = '#00b894'
YELLOW = '#f2a600'
MAGENTA = '#ee7fac'
GREEN = '#008a17'
TEXT_PRI = '#191919'
TEXT_SEC = '#666666'
SURFACE = '#ffffff'
GRID = '#e0e0e0'

plt.rcParams.update({
    'font.family': 'sans-serif',
    'font.sans-serif': ['Inter', 'Helvetica Neue', 'Arial', 'sans-serif'],
    'font.size': 12,
    'axes.labelcolor': TEXT_PRI,
    'axes.edgecolor': GRID,
    'xtick.color': TEXT_SEC,
    'ytick.color': TEXT_SEC,
    'text.color': TEXT_PRI,
    'axes.facecolor': SURFACE,
    'figure.facecolor': SURFACE,
    'grid.color': GRID,
    'grid.linewidth': 0.5,
})


def save(fig, name, dpi=150, bg=None):
    fig.savefig(f'{OUT}/{name}', dpi=dpi, bbox_inches='tight',
                facecolor=bg or fig.get_facecolor(), edgecolor='none')
    plt.close(fig)
    print(f'  wrote {name}')


# ── Figure 1: Dispatch loop diagram (keep existing, skip) ──


# ── Figure 2: Execution time by variant (bar chart with MAD error bars) ──
def fig2():
    variants = ['V0\nBaseline', 'V1\nImm+Bottom', 'V2\nFused+Bottom', 'V3\nCombined']
    times   = [482, 430, 397, 365]
    mads    = [2.7, 3.4, 2.5, 5.8]
    colors  = [TEXT_SEC, BLUE, BLUE, BLUE]

    fig, ax = plt.subplots(figsize=(8, 4.5))
    bars = ax.bar(variants, times, color=colors, width=0.55,
                  edgecolor='none', zorder=3)
    ax.errorbar(range(len(variants)), times, yerr=mads, fmt='none',
                ecolor=TEXT_PRI, capsize=4, capthick=1.2, linewidth=1.2, zorder=4)

    # Direct labels
    for bar, t, m in zip(bars, times, mads):
        ax.text(bar.get_x() + bar.get_width()/2, t + m + 8,
                f'{t} ms', ha='center', va='bottom', fontsize=11,
                fontweight='medium', color=TEXT_PRI)

    # Percentage annotation for V3
    ax.annotate('−24.3%', xy=(3, 365), xytext=(3.55, 420),
                fontsize=13, fontweight='bold', color=BLUE,
                ha='center', va='center',
                arrowprops=dict(arrowstyle='->', color=BLUE, lw=1.5))

    ax.set_ylabel('Execution time (ms)', fontsize=12)
    ax.set_title('Integer accumulation loop — N = 100,000,000',
                 fontsize=13, fontweight='medium', pad=12)
    ax.set_ylim(0, 560)
    ax.yaxis.set_major_locator(mticker.MultipleLocator(100))
    ax.grid(axis='y', zorder=0)
    ax.spines['top'].set_visible(False)
    ax.spines['right'].set_visible(False)

    # Subtitle
    fig.text(0.13, -0.02, 'Median of 11 runs ± MAD. Intel i5-13500T P-core, Rust 1.95 / LLVM 22.1.',
             fontsize=9, color=TEXT_SEC)

    save(fig, '02-execution-time.png')


# ── Figure 3: Per-iteration metrics (grouped bar) ──
def fig3():
    variants = ['V0', 'V1', 'V2', 'V3']
    cycles   = [20.8, 18.9, 16.8, 16.1]
    instrs   = [100, 84, 69, 64]
    l1d      = [28.0, 25.0, 21.0, 20.0]

    x = np.arange(len(variants))
    w = 0.22

    fig, ax = plt.subplots(figsize=(8, 4.5))
    b1 = ax.bar(x - w, cycles, w, label='Cycles / iter', color=BLUE,
                edgecolor='none', zorder=3)
    b2 = ax.bar(x, [i/5 for i in instrs], w, label='Instructions / iter (÷5)',
                color=ORANGE, edgecolor='none', zorder=3)
    b3 = ax.bar(x + w, l1d, w, label='L1d loads / iter', color=AQUA,
                edgecolor='none', zorder=3)

    # Direct labels on cycles bars
    for bar, v in zip(b1, cycles):
        ax.text(bar.get_x() + bar.get_width()/2, v + 0.5,
                f'{v:.1f}', ha='center', va='bottom', fontsize=9, color=TEXT_SEC)

    ax.set_xticks(x)
    ax.set_xticklabels(variants)
    ax.set_ylabel('Count per iteration', fontsize=12)
    ax.set_title('Per-iteration hardware metrics (V0–V3)',
                 fontsize=13, fontweight='medium', pad=12)
    ax.set_ylim(0, 32)
    ax.legend(loc='upper right', fontsize=10, framealpha=0.9)
    ax.grid(axis='y', zorder=0)
    ax.spines['top'].set_visible(False)
    ax.spines['right'].set_visible(False)

    fig.text(0.13, -0.02, 'Instructions divided by 5 for scale. perf stat -r 5, CPU 4 (P-core).',
             fontsize=9, color=TEXT_SEC)

    save(fig, '03-per-iteration-metrics.png')


# ── Figure 4: Full 2³ factorial (cycle-based) ──
def fig4():
    variants = ['V0\nnone', 'A_imm\nimm', 'A_bot\nbottom',
                'A_fus\nfused', 'V1\nimm+bot',
                'A_if\nimm+fus', 'V2\nbot+fus', 'V3\nall']
    cycles  = [2.09, 1.98, 1.90, 1.72, 1.89, 1.59, 1.65, 1.55]
    disps   = [5, 5, 4, 4, 4, 4, 3, 3]
    pcts    = ['—', '−4.9%', '−9.1%', '−17.5%', '−9.6%',
               '−23.8%', '−21.0%', '−25.6%']
    colors  = [TEXT_SEC, YELLOW, AQUA, ORANGE, GREEN, MAGENTA, '#7c4dff', BLUE]

    fig, ax = plt.subplots(figsize=(12, 5.5))
    bars = ax.bar(range(len(variants)), cycles, color=colors, width=0.55,
                  edgecolor='none', zorder=3)

    for i, (bar, c, p, d) in enumerate(zip(bars, cycles, pcts, disps)):
        label = f'{c:.2f} B'
        ax.text(bar.get_x() + bar.get_width()/2, c + 0.03,
                label, ha='center', va='bottom', fontsize=9,
                fontweight='medium', color=TEXT_PRI)
        if i > 0:
            ax.text(bar.get_x() + bar.get_width()/2, c + 0.10,
                    p, ha='center', va='bottom', fontsize=9,
                    fontweight='bold', color=colors[i])
        ax.text(bar.get_x() + bar.get_width()/2, 0.06,
                f'{d}d/it', ha='center', va='bottom', fontsize=8,
                color='white', fontweight='medium')

    ax.set_xticks(range(len(variants)))
    ax.set_xticklabels(variants, fontsize=8)
    ax.set_ylabel('CPU cycles (billions)', fontsize=12)
    ax.set_title('2³ factorial: cycle reduction by technique combination (N = 100,000,000)',
                 fontsize=13, fontweight='medium', pad=12)
    ax.set_ylim(0, 2.5)
    ax.yaxis.set_major_locator(mticker.MultipleLocator(0.5))
    ax.grid(axis='y', zorder=0)
    ax.spines['top'].set_visible(False)
    ax.spines['right'].set_visible(False)

    fig.text(0.07, -0.02,
             'Cycle counts from perf stat -r 5. '
             'All 2³ = 8 combinations of imm (inline immediates), bottom (test-at-bottom), fused (compare-and-branch).',
             fontsize=9, color=TEXT_SEC)

    save(fig, '04-dispatch-elimination.png')


# ── Cover image (1920×1008) ──
def cover():
    fig = plt.figure(figsize=(19.2, 10.08))
    fig.patch.set_facecolor('#0d1117')

    # Main title area
    ax = fig.add_axes([0.05, 0.05, 0.9, 0.9])
    ax.set_facecolor('#0d1117')
    ax.set_xlim(0, 10)
    ax.set_ylim(0, 10)
    ax.axis('off')

    # Title text
    ax.text(5, 7.5, 'Optimizing Loop Execution\nin a Bytecode Interpreter',
            ha='center', va='center', fontsize=42, fontweight='bold',
            color='#e6edf3', linespacing=1.3)

    ax.text(5, 5.5, 'Without a JIT Compiler',
            ha='center', va='center', fontsize=30, fontweight='light',
            color='#8b949e')

    # Key results
    ax.text(2.5, 3.5, '24.3%', ha='center', va='center',
            fontsize=60, fontweight='bold', color='#58a6ff')
    ax.text(2.5, 2.5, 'reduction in\nexecution time', ha='center', va='center',
            fontsize=16, color='#8b949e', linespacing=1.4)

    ax.text(5, 3.5, '40%', ha='center', va='center',
            fontsize=64, fontweight='bold', color='#3fb950')
    ax.text(5, 2.5, 'fewer dispatches\nper iteration', ha='center', va='center',
            fontsize=16, color='#8b949e', linespacing=1.4)

    ax.text(7.5, 3.5, '36%', ha='center', va='center',
            fontsize=64, fontweight='bold', color='#f47230')
    ax.text(7.5, 2.5, 'fewer retired\ninstructions', ha='center', va='center',
            fontsize=16, color='#8b949e', linespacing=1.4)

    # Bottom line
    ax.text(5, 1.0,
            'Inline immediates · Fused compare-and-branch · Loop inversion',
            ha='center', va='center', fontsize=14, color='#484f58')

    save(fig, 'cover.png', dpi=100)


# ── OG Cover (1200×630) ──
def og_cover():
    fig = plt.figure(figsize=(12, 6.3))
    fig.patch.set_facecolor('#0d1117')

    ax = fig.add_axes([0.05, 0.05, 0.9, 0.9])
    ax.set_facecolor('#0d1117')
    ax.set_xlim(0, 10)
    ax.set_ylim(0, 10)
    ax.axis('off')

    ax.text(5, 7.0, 'Optimizing Loop Execution\nin a Bytecode Interpreter',
            ha='center', va='center', fontsize=28, fontweight='bold',
            color='#e6edf3', linespacing=1.3)

    ax.text(5, 5.0, 'Without a JIT Compiler',
            ha='center', va='center', fontsize=20, fontweight='light',
            color='#8b949e')

    ax.text(3, 3.0, '24.3% reduction', ha='center', va='center',
            fontsize=26, fontweight='bold', color='#58a6ff')
    ax.text(5, 3.0, '40% fewer\ndispatches', ha='center', va='center',
            fontsize=16, fontweight='bold', color='#3fb950', linespacing=1.3)
    ax.text(7, 3.0, '36% fewer\ninstructions', ha='center', va='center',
            fontsize=16, fontweight='bold', color='#f47230', linespacing=1.3)

    ax.text(5, 1.2, 'mauroalexandre.com.br', ha='center', va='center',
            fontsize=12, color='#484f58')

    save(fig, 'og-cover.png', dpi=100)


# ── Figure 1: Dispatch loop diagram ──
def fig1():
    fig = plt.figure(figsize=(8, 4.5))
    ax = fig.add_axes([0.05, 0.05, 0.9, 0.9])
    ax.set_xlim(-1.5, 11.5)
    ax.set_ylim(-1, 5)
    ax.axis('off')
    ax.set_facecolor(SURFACE)

    steps = ['Fetch\nInstruction', 'Decode\nOpcode', 'Dispatch\n(jump table)',
             'Execute\nHandler', 'Advance\nPC']
    xs = [0, 2.5, 5, 7.5, 10]
    y = 2.5

    for i, (x, label) in enumerate(zip(xs, steps)):
        color = BLUE if i == 2 else TEXT_SEC
        bbox = dict(boxstyle='round,pad=0.5', facecolor='#f0f4f8' if i != 2 else '#e8f0fe',
                    edgecolor=color, linewidth=1.5)
        ax.text(x, y, label, ha='center', va='center', fontsize=11,
                fontweight='medium', color=color, bbox=bbox)

    # Arrows between boxes
    for i in range(len(xs)-1):
        ax.annotate('', xy=(xs[i+1]-0.9, y), xytext=(xs[i]+0.9, y),
                    arrowprops=dict(arrowstyle='->', color=TEXT_SEC, lw=1.5))

    # Loop-back arrow
    ax.annotate('', xy=(xs[0]-0.1, y+1.2), xytext=(xs[-1]+0.1, y+1.2),
                arrowprops=dict(arrowstyle='->', color=BLUE, lw=1.5,
                                connectionstyle='arc3,rad=0.3'))
    ax.text(5, 4.3, 'repeat for each instruction', ha='center', va='center',
            fontsize=10, color=BLUE, fontstyle='italic')

    # Title
    ax.text(5, 0.3, 'Figure 1. The bytecode dispatch loop',
            ha='center', va='center', fontsize=11, fontweight='medium',
            color=TEXT_PRI)

    save(fig, '01-dispatch-loop.png')


if __name__ == '__main__':
    print('Generating charts...')
    fig1()
    fig2()
    fig3()
    fig4()
    cover()
    og_cover()
    print('Done.')
