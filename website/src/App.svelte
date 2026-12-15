<script lang="ts">
  import Navbar from './components/Navbar.svelte';
  import Hero from './components/Hero.svelte';
  import Manifesto from './components/Manifesto.svelte';
  import MultiScreenSim from './components/MultiScreenSim.svelte';
  import ShaderShowcase from './components/ShaderShowcase.svelte';
  import FeatureRows from './components/FeatureRows.svelte';
  import ArchitectureCompare from './components/ArchitectureCompare.svelte';
  import DownloadSection from './components/DownloadSection.svelte';
  import FaqSection from './components/FaqSection.svelte';
</script>

<Navbar />
<main>
  <Hero />
  <Manifesto />
  <MultiScreenSim />
  <ShaderShowcase />
  <FeatureRows />
  <ArchitectureCompare />
  <DownloadSection />
  <FaqSection />
</main>
