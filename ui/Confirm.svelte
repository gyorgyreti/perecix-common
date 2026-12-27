<script lang="ts">
  // A question in the place of the buttons that led to it, such as at the bottom of a card (Card.svelte).
  interface Props {
    text: string;
    yes: string;
    no: string;
    onyes: () => void;
    onno: () => void;
  }
  let { text, yes, no, onyes, onno }: Props = $props();
</script>

<div role="alertdialog" aria-label={text}>
  <span class="text">{text}</span>
  <!-- The two stay beside each other, also where there is no room for them after the question. -->
  <span class="buttons">
    <button type="button" class="btn small" onclick={onno}>{no}</button>
    <button type="button" class="btn small danger" onclick={onyes}>{yes}</button>
  </span>
</div>

<style>
  div {
    flex: 1;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  .buttons {
    display: flex;
    gap: 8px;
    margin-left: auto;
  }
  .text {
    flex: 1 1 100px;
    min-width: 0;
    overflow-wrap: anywhere;
  }
</style>
